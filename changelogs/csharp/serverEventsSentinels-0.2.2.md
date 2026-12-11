## serverEventsSentinels: 0.2.2 - 2026-12-10
### :bug: Bug Fixes
- behind the errorOnStreamEndBeforeSentinel fix flag, a read of an event stream with an end-of-stream sentinel that fails with an IOException because its cancellation token was cancelled now throws OperationCanceledException instead of EndOfStreamException *(commit by [@2ynn](https://github.com/2ynn))*
