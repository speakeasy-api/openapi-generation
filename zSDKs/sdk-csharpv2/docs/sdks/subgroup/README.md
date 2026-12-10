# Group.SubGroup

## Overview

### Available Operations

* [SubGroupOp](#subgroupop) - An operation at the group's top level

## SubGroupOp

An operation at the group's top level

### Example Usage

<!-- UsageSnippet language="csharp" operationID="subGroupOp" method="get" path="/group/subgroup" -->
```csharp
using Speakeasy.OpenAPI;

var sdk = new SDK();

var res = await sdk.Group.SubGroup.SubGroupOpAsync();

// handle response
```

### Parameters

| Parameter                                                                                                                                                                                                                        | Type                                                                                                                                                                                                                             | Required                                                                                                                                                                                                                         | Description                                                                                                                                                                                                                      |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `options`                                                                                                                                                                                                                        | `SubGroupOpOptions`                                                                                                                                                                                                              | :heavy_minus_sign:                                                                                                                                                                                                               | Optional parameters.                                                                                                                                                                                                             |
| `options.Timeout`                                                                                                                                                                                                                | *TimeSpan?*                                                                                                                                                                                                                      | :heavy_minus_sign:                                                                                                                                                                                                               | The deadline of each attempt, covering the request and the reading of its response (the whole stream for server-sent events). Null uses the SDK timeout, then the API's default; Timeout.InfiniteTimeSpan disables the deadline. |
| `cancellationToken`                                                                                                                                                                                                              | *CancellationToken*                                                                                                                                                                                                              | :heavy_minus_sign:                                                                                                                                                                                                               | An optional cancellation token to signal when the operation should be aborted.                                                                                                                                                   |

### Response

**[SubGroupOpResponse](../..//SubGroupOpResponse.md)**

### Errors

| Error Type   | Status Code  | Content Type |
| ------------ | ------------ | ------------ |
| SDKException | 4XX, 5XX     | \*/\*        |