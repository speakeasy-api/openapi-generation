//! Responses that arrive as a stream of items.

#![allow(dead_code)]

use crate::errors::Error;
use serde::de::DeserializeOwned;

#[derive(Debug, Clone, Copy)]
pub(crate) enum Framing {
    ServerSentEvents { sentinel: Option<&'static str> },
    JsonLines,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StreamState {
    Reading,
    Eof,
    Done,
}

/// A response whose items are read one at a time as the server sends them.
///
/// Dropping the stream closes the connection.
#[derive(Debug)]
pub struct EventStream<T> {
    response: reqwest::Response,
    status: u16,
    framing: Framing,
    buffer: Vec<u8>,
    scanned: usize,
    started: bool,
    state: StreamState,
    marker: std::marker::PhantomData<fn() -> T>,
}

const BYTE_ORDER_MARK: &[u8] = b"\xEF\xBB\xBF";

fn line_end(buffer: &[u8], at: usize, ended: bool) -> Option<usize> {
    match buffer.get(at) {
        Some(b'\n') => Some(1),
        Some(b'\r') => match buffer.get(at + 1) {
            Some(b'\n') => Some(2),
            Some(_) => Some(1),
            None if ended => Some(1),
            None => None,
        },
        _ => Some(0),
    }
}

fn frame_end(
    buffer: &[u8],
    scanned: &mut usize,
    framing: Framing,
    ended: bool,
) -> Option<(usize, usize)> {
    let mut at = *scanned;
    while at < buffer.len() {
        let Some(first) = line_end(buffer, at, ended) else {
            break;
        };
        if first == 0 {
            at += 1;
            continue;
        }
        if matches!(framing, Framing::JsonLines) {
            return Some((at, at + first));
        }
        let next = at + first;
        if next >= buffer.len() && !ended {
            break;
        }
        match line_end(buffer, next, ended) {
            None => break,
            Some(0) => at = next,
            Some(second) => return Some((at, next + second)),
        }
    }
    *scanned = at;
    None
}

fn take_frame(
    buffer: &mut Vec<u8>,
    scanned: &mut usize,
    framing: Framing,
    ended: bool,
) -> Option<Vec<u8>> {
    let (end, resume) = frame_end(buffer, scanned, framing, ended)?;
    let rest = buffer.split_off(resume);
    let mut frame = std::mem::replace(buffer, rest);
    frame.truncate(end);
    *scanned = 0;
    Some(frame)
}

enum Frame<T> {
    Item(Result<T, Error>),
    Skip,
    End,
}

fn decode_event<T: DeserializeOwned>(
    status: u16,
    frame: &[u8],
    sentinel: Option<&str>,
) -> Frame<T> {
    let text = String::from_utf8_lossy(frame);
    let mut event = serde_json::Map::new();
    let mut data: Option<String> = None;

    for line in text.split(['\n', '\r']) {
        if line.is_empty() || line.starts_with(':') {
            continue;
        }
        let (field, value) = line.split_once(':').unwrap_or((line, ""));
        let value = value.strip_prefix(' ').unwrap_or(value);
        match field {
            "data" => match &mut data {
                Some(data) => {
                    data.push('\n');
                    data.push_str(value);
                }
                None => data = Some(value.to_string()),
            },
            "event" | "id" => {
                event.insert(field.to_string(), value.into());
            }
            "retry" => {
                if let Ok(retry) = value.parse::<u64>() {
                    event.insert(field.to_string(), retry.into());
                }
            }
            _ => {}
        }
    }

    let Some(data) = data else {
        return Frame::Skip;
    };
    if sentinel == Some(data.as_str()) {
        return Frame::End;
    }

    let mut mismatch = None;
    if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&data) {
        let mut typed = event.clone();
        typed.insert("data".to_string(), parsed);
        let bytes = serde_json::Value::Object(typed).to_string();
        match crate::utils::decode(status, bytes.as_bytes()) {
            Ok(item) => return Frame::Item(Ok(item)),
            Err(err) => mismatch = Some(err),
        }
    }

    event.insert("data".to_string(), data.into());
    let bytes = serde_json::Value::Object(event).to_string();
    Frame::Item(
        crate::utils::decode(status, bytes.as_bytes()).map_err(|err| mismatch.unwrap_or(err)),
    )
}

impl Framing {
    fn decode<T: DeserializeOwned>(self, status: u16, frame: &[u8]) -> Frame<T> {
        match self {
            Self::ServerSentEvents { sentinel } => decode_event(status, frame, sentinel),
            Self::JsonLines if frame.iter().all(u8::is_ascii_whitespace) => Frame::Skip,
            Self::JsonLines => Frame::Item(crate::utils::decode(status, frame)),
        }
    }
}

impl<T: DeserializeOwned> EventStream<T> {
    pub(crate) fn new(response: reqwest::Response, framing: Framing) -> Self {
        EventStream {
            status: response.status().as_u16(),
            response,
            framing,
            buffer: Vec::new(),
            scanned: 0,
            started: false,
            state: StreamState::Reading,
            marker: std::marker::PhantomData,
        }
    }

    /// Returns the next item, or `None` once the stream has ended.
    ///
    /// After an error that is not [`Error::Decode`] the stream is over.
    pub async fn next(&mut self) -> Option<Result<T, Error>> {
        while self.state != StreamState::Done {
            let eof = self.state == StreamState::Eof;
            if !self.started
                && (eof
                    || self.buffer.len() >= BYTE_ORDER_MARK.len()
                    || !BYTE_ORDER_MARK.starts_with(&self.buffer))
            {
                self.started = true;
                if self.buffer.starts_with(BYTE_ORDER_MARK) {
                    self.buffer.drain(..BYTE_ORDER_MARK.len());
                }
            }
            while self.started {
                let Some(frame) =
                    take_frame(&mut self.buffer, &mut self.scanned, self.framing, eof)
                else {
                    break;
                };
                match self.framing.decode(self.status, &frame) {
                    Frame::Item(item) => return Some(item),
                    Frame::Skip => {}
                    Frame::End => {
                        self.state = StreamState::Done;
                        self.buffer.clear();
                        return None;
                    }
                }
            }
            if eof {
                self.state = StreamState::Done;
                // At EOF, a final sentinel can complete an unterminated frame.
                // Other data frames on a sentinel stream need their blank line.
                let tail = std::mem::take(&mut self.buffer);
                return match (self.framing, self.framing.decode(self.status, &tail)) {
                    (_, Frame::End) => None,
                    (Framing::ServerSentEvents { sentinel: Some(_) }, _) => {
                        Some(Err(Error::TruncatedStream))
                    }
                    (_, Frame::Item(item)) => Some(item),
                    (_, Frame::Skip) => None,
                };
            }

            match self.response.chunk().await {
                Ok(Some(chunk)) => self.buffer.extend_from_slice(&chunk),
                Ok(None) => self.state = StreamState::Eof,
                Err(err) => {
                    self.state = StreamState::Done;
                    self.buffer.clear();
                    return Some(Err(Error::transport(err)));
                }
            }
        }
        None
    }
}

#[cfg(feature = "stream")]
impl<T: DeserializeOwned> futures_core::Stream for EventStream<T> {
    type Item = Result<T, Error>;

    fn poll_next(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        std::future::Future::poll(std::pin::pin!(self.get_mut().next()), cx)
    }
}

pub(crate) async fn read_events<T: DeserializeOwned>(
    response: reqwest::Response,
    sentinel: Option<&'static str>,
) -> Result<EventStream<T>, Error> {
    Ok(EventStream::new(
        response,
        Framing::ServerSentEvents { sentinel },
    ))
}

pub(crate) async fn read_json_lines<T: DeserializeOwned>(
    response: reqwest::Response,
) -> Result<EventStream<T>, Error> {
    Ok(EventStream::new(response, Framing::JsonLines))
}
