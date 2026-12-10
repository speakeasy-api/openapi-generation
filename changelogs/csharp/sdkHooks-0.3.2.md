## sdkHooks: 0.3.2 - 2026-12-09
### :bug: Bug Fixes
- call AfterSuccess hooks only for responses that are not an error status and were not handled by AfterError hooks, behind the skipAfterSuccessHookOnError fix flag, on by default for new SDKs *(commit by [@2ynn](https://github.com/2ynn))*
