## serverEventsSentinels: 0.2.1 - 2026-12-09
### :bug: Bug Fixes
- behind the errorOnStreamEndBeforeSentinel fix flag, on by default for new SDKs, an event stream that declares an end-of-stream sentinel and ends before receiving it now throws an EndOfStreamException from Next() and await foreach, instead of ending as if complete; events received before the truncation are still returned, a final sentinel frame without its terminating blank line still completes the stream, and streams without a sentinel are unchanged *(commit by [@2ynn](https://github.com/2ynn))*
