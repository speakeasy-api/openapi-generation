# TestGroup.Tag2

## Overview

### Available Operations

* [PostTest](#posttest) - Post Test2

## PostTest

This is a test endpoint.
It has a description.

### Example Usage

<!-- UsageSnippet language="csharp" operationID="postTest2" method="post" path="/test2" -->
```csharp
using NodaTime;
using Speakeasy.OpenAPI;
using Speakeasy.OpenAPI.Models;
using System;
using System.Collections.Generic;
using System.Numerics;

var sdk = new SDK(
    deprecatedQueryParam1: "some example query param",
    deprecatedQueryParam2: "some example query param",
    security: new Security() {
        MyApiKey = new MyApiKey() {
            MyApiKeyValue = "<YOUR_API_KEY_HERE>",
        },
    }
);

var res = await sdk.TestGroup.Tag2.PostTestAsync(body: new Test2Request() {
    Obj = new ExhaustiveObject() {
        Str = "example",
        Bool = true,
        Integer = 999999,
        Int32 = 1,
        Num = 1.1D,
        Float32 = 8499.3F,
        Date = NodaTime.LocalDate.FromDateTime(System.DateTime.Parse("2020-01-01")),
        DateTime = System.DateTime.Parse("2020-01-01T00:00:00Z").ToUniversalTime(),
        Anything = "<value>",
        BoolOpt = true,
        IntOptNull = 999999,
        NumOptNull = 1.1D,
        IntEnum = IntEnum.Third,
        Int32Enum = Int32Enum.SixtyNine,
        Bigint = System.Numerics.BigInteger.Parse("593288"),
        DecimalStr = 7028.3M,
        Obj = new SimpleObject() {
            Str = "example",
        },
        Map = new Dictionary<string, SimpleObject>() {

        },
        Arr = new List<SimpleObject>() {},
        Any = Any.CreateStr(
            "<value>"
        ),
        NullableIntEnum = NullableIntEnum.Third,
        NullableStringEnum = NullableStringEnum.Second,
        Color = Color.Green,
        Icon = Icon.Tick,
        HeroWidth = HeroWidth.FourHundredAndEighty,
    },
    Type = Speakeasy.OpenAPI.Models.Type.SuperType1,
});

// handle response
```

### Parameters

| Parameter                                                                                                                                                                                                                        | Type                                                                                                                                                                                                                             | Required                                                                                                                                                                                                                         | Description                                                                                                                                                                                                                      | Example                                                                                                                                                                                                                          |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `body`                                                                                                                                                                                                                           | [Test2Request](../../Test2Request.md)                                                                                                                                                                                            | :heavy_check_mark:                                                                                                                                                                                                               | N/A                                                                                                                                                                                                                              |                                                                                                                                                                                                                                  |
| `options`                                                                                                                                                                                                                        | `PostTest2Options`                                                                                                                                                                                                               | :heavy_minus_sign:                                                                                                                                                                                                               | Optional parameters.                                                                                                                                                                                                             |                                                                                                                                                                                                                                  |
| `options.DeprecatedQueryParam1`                                                                                                                                                                                                  | *string?*                                                                                                                                                                                                                        | :heavy_minus_sign:                                                                                                                                                                                                               | :warning: **DEPRECATED**: This will be removed in a future release, please migrate away from it as soon as possible.                                                                                                             | some example query param                                                                                                                                                                                                         |
| `options.DeprecatedQueryParam2`                                                                                                                                                                                                  | *string?*                                                                                                                                                                                                                        | :heavy_minus_sign:                                                                                                                                                                                                               | :warning: **DEPRECATED**: This will be removed in a future release, please migrate away from it as soon as possible.                                                                                                             | some example query param                                                                                                                                                                                                         |
| `options.ServerUrl`                                                                                                                                                                                                              | *string?*                                                                                                                                                                                                                        | :heavy_minus_sign:                                                                                                                                                                                                               | The server URL to use for this operation. If not provided, the default server URL will be used.                                                                                                                                  | http://localhost:8080                                                                                                                                                                                                            |
| `options.RetryConfig`                                                                                                                                                                                                            | *RetryConfig?*                                                                                                                                                                                                                   | :heavy_minus_sign:                                                                                                                                                                                                               | The retry configuration to use for this operation.                                                                                                                                                                               |                                                                                                                                                                                                                                  |
| `options.Timeout`                                                                                                                                                                                                                | *TimeSpan?*                                                                                                                                                                                                                      | :heavy_minus_sign:                                                                                                                                                                                                               | The deadline of each attempt, covering the request and the reading of its response (the whole stream for server-sent events). Null uses the SDK timeout, then the API's default; Timeout.InfiniteTimeSpan disables the deadline. |                                                                                                                                                                                                                                  |
| `cancellationToken`                                                                                                                                                                                                              | *CancellationToken*                                                                                                                                                                                                              | :heavy_minus_sign:                                                                                                                                                                                                               | An optional cancellation token to signal when the operation should be aborted.                                                                                                                                                   |                                                                                                                                                                                                                                  |

### Response

**[PostTest2Response](../..//PostTest2Response.md)**

### Errors

| Error Type                  | Status Code                 | Content Type                |
| --------------------------- | --------------------------- | --------------------------- |
| BadRequestResponseException | 400                         | application/json            |
| ErrorsError                 | 404                         | application/json            |
| Test2ResponseException      | 500                         | application/json            |
| SDKException                | 4XX, 5XX                    | \*/\*                       |