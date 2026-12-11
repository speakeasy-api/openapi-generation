# Tag1

## Overview

The first tag.

### Available Operations

* [~~Deprecated1~~](#deprecated1) - Deprecated Operation :warning: **Deprecated** Use [GetRequestBodyFlattenedAway](docs/sdks/sdk/README.md#getrequestbodyflattenedaway) instead.
* [Auth](#auth) - This operation aims at testing available OAuth2 scopes collection:
 - only operation with oauth2 authorizationCode security flow
 - belongs to a subSDK

* [ListTest1](#listtest1) - Get Test1
* [PostFileWithEncoding](#postfilewithencoding) - Post File With Encoding

## ~~Deprecated1~~

Deprecated Operation

> :warning: **DEPRECATED**: This endpoint is deprecated.. Use `GetRequestBodyFlattenedAway` instead.

### Example Usage

<!-- UsageSnippet language="csharp" operationID="deprecated1" method="get" path="/deprecated" -->
```csharp
using Speakeasy.OpenAPI;

var sdk = new SDK();

var res = await sdk.Tag1.Deprecated1Async();

// handle response
```

### Parameters

| Parameter                                                                                                                                                                                                                        | Type                                                                                                                                                                                                                             | Required                                                                                                                                                                                                                         | Description                                                                                                                                                                                                                      | Example                                                                                                                                                                                                                          |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `options`                                                                                                                                                                                                                        | `Deprecated1Options`                                                                                                                                                                                                             | :heavy_minus_sign:                                                                                                                                                                                                               | Optional parameters.                                                                                                                                                                                                             |                                                                                                                                                                                                                                  |
| `options.ServerUrl`                                                                                                                                                                                                              | *string?*                                                                                                                                                                                                                        | :heavy_minus_sign:                                                                                                                                                                                                               | The server URL to use for this operation. If not provided, the default server URL will be used.                                                                                                                                  | http://localhost:8080                                                                                                                                                                                                            |
| `options.Timeout`                                                                                                                                                                                                                | *TimeSpan?*                                                                                                                                                                                                                      | :heavy_minus_sign:                                                                                                                                                                                                               | The deadline of each attempt, covering the request and the reading of its response (the whole stream for server-sent events). Null uses the SDK timeout, then the API's default; Timeout.InfiniteTimeSpan disables the deadline. |                                                                                                                                                                                                                                  |
| `cancellationToken`                                                                                                                                                                                                              | *CancellationToken*                                                                                                                                                                                                              | :heavy_minus_sign:                                                                                                                                                                                                               | An optional cancellation token to signal when the operation should be aborted.                                                                                                                                                   |                                                                                                                                                                                                                                  |

### Response

**[Deprecated1Response](../..//Deprecated1Response.md)**

### Errors

| Error Type   | Status Code  | Content Type |
| ------------ | ------------ | ------------ |
| SDKException | 4XX, 5XX     | \*/\*        |

## Auth

This operation aims at testing available OAuth2 scopes collection:
 - only operation with oauth2 authorizationCode security flow
 - belongs to a subSDK


### Example Usage

<!-- UsageSnippet language="csharp" operationID="auth" method="get" path="/auth" -->
```csharp
using Speakeasy.OpenAPI;
using Speakeasy.OpenAPI.Models;

var sdk = new SDK();

var res = await sdk.Tag1.AuthAsync(security: new AuthSecurity() {
    AccessToken = "<YOUR_ACCESS_TOKEN_HERE>",
});

// handle response
```

### Parameters

| Parameter                                                                                                                                                                                                                        | Type                                                                                                                                                                                                                             | Required                                                                                                                                                                                                                         | Description                                                                                                                                                                                                                      |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `security`                                                                                                                                                                                                                       | [AuthSecurity](../../AuthSecurity.md)                                                                                                                                                                                            | :heavy_check_mark:                                                                                                                                                                                                               | The security requirements to use for the request.                                                                                                                                                                                |
| `options`                                                                                                                                                                                                                        | `AuthOptions`                                                                                                                                                                                                                    | :heavy_minus_sign:                                                                                                                                                                                                               | Optional parameters.                                                                                                                                                                                                             |
| `options.Timeout`                                                                                                                                                                                                                | *TimeSpan?*                                                                                                                                                                                                                      | :heavy_minus_sign:                                                                                                                                                                                                               | The deadline of each attempt, covering the request and the reading of its response (the whole stream for server-sent events). Null uses the SDK timeout, then the API's default; Timeout.InfiniteTimeSpan disables the deadline. |
| `cancellationToken`                                                                                                                                                                                                              | *CancellationToken*                                                                                                                                                                                                              | :heavy_minus_sign:                                                                                                                                                                                                               | An optional cancellation token to signal when the operation should be aborted.                                                                                                                                                   |

### Response

**[AuthResponse](../..//AuthResponse.md)**

### Errors

| Error Type   | Status Code  | Content Type |
| ------------ | ------------ | ------------ |
| SDKException | 4XX, 5XX     | \*/\*        |

## ListTest1

This is a {{test}} endpoint.
It has a description.

### Example Usage

<!-- UsageSnippet language="csharp" operationID="listTest1" method="get" path="/test1/{page}" -->
```csharp
using Speakeasy.OpenAPI;
using Speakeasy.OpenAPI.Models;

var sdk = new SDK(
    queryParam1: "some example query param",
    security: new Security() {
        MyApiKey = new MyApiKey() {
            MyApiKeyValue = "<YOUR_API_KEY_HERE>",
        },
    }
);

ListTest1Response? res = await sdk.Tag1.ListTest1Async(
    queryParam2: QueryParam2.One,
    page: 100,
    headerParam1: "some example header param"
);

while(res != null)
{
    // handle items

    res = await res.Next!();
}
```

### Parameters

| Parameter                                                                                                                                                                                                                                   | Type                                                                                                                                                                                                                                        | Required                                                                                                                                                                                                                                    | Description                                                                                                                                                                                                                                 | Example                                                                                                                                                                                                                                     |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `queryParam2`                                                                                                                                                                                                                               | [QueryParam2](../../QueryParam2.md)                                                                                                                                                                                                         | :heavy_check_mark:                                                                                                                                                                                                                          | An [enum](https://enum.com) "query parameter"<br/>that is not easily described in a single line.<br/><br/>**Available Values:**<br/>\| Value \| Description \|<br/>\|-------\|-------------\|<br/>\| 0     \| No data     \|<br/>\| 1     \| Partial     \|<br/>\| 2     \| Complete    \| | 1                                                                                                                                                                                                                                           |
| `page`                                                                                                                                                                                                                                      | *long*                                                                                                                                                                                                                                      | :heavy_check_mark:                                                                                                                                                                                                                          | N/A                                                                                                                                                                                                                                         | 100                                                                                                                                                                                                                                         |
| `headerParam1`                                                                                                                                                                                                                              | *string*                                                                                                                                                                                                                                    | :heavy_check_mark:                                                                                                                                                                                                                          | N/A                                                                                                                                                                                                                                         | some example header param                                                                                                                                                                                                                   |
| `options`                                                                                                                                                                                                                                   | `ListTest1Options`                                                                                                                                                                                                                          | :heavy_minus_sign:                                                                                                                                                                                                                          | Optional parameters.                                                                                                                                                                                                                        |                                                                                                                                                                                                                                             |
| `options.QueryParam1`                                                                                                                                                                                                                       | *string?*                                                                                                                                                                                                                                   | :heavy_minus_sign:                                                                                                                                                                                                                          | N/A                                                                                                                                                                                                                                         | some example query param                                                                                                                                                                                                                    |
| `options.ServerUrl`                                                                                                                                                                                                                         | *string?*                                                                                                                                                                                                                                   | :heavy_minus_sign:                                                                                                                                                                                                                          | The server URL to use for this operation. If not provided, the default server URL will be used.                                                                                                                                             | http://localhost:8080                                                                                                                                                                                                                       |
| `options.Timeout`                                                                                                                                                                                                                           | *TimeSpan?*                                                                                                                                                                                                                                 | :heavy_minus_sign:                                                                                                                                                                                                                          | The deadline of each attempt, covering the request and the reading of its response (the whole stream for server-sent events). Null uses the SDK timeout, then the API's default; Timeout.InfiniteTimeSpan disables the deadline.            |                                                                                                                                                                                                                                             |
| `cancellationToken`                                                                                                                                                                                                                         | *CancellationToken*                                                                                                                                                                                                                         | :heavy_minus_sign:                                                                                                                                                                                                                          | An optional cancellation token to signal when the operation should be aborted.                                                                                                                                                              |                                                                                                                                                                                                                                             |

### Response

**[ListTest1Response](../..//ListTest1Response.md)**

### Errors

| Error Type                  | Status Code                 | Content Type                |
| --------------------------- | --------------------------- | --------------------------- |
| BadRequestResponseException | 400                         | application/json            |
| ErrorsError                 | 500                         | application/json            |
| SDKException                | 4XX, 5XX                    | \*/\*                       |

## PostFileWithEncoding

This endpoint tests the encoding field with multipart/form-data content type.
According to OpenAPI 3.0.3 spec, the encoding field is valid for both
application/x-www-form-urlencoded and multipart/* media types.

This test includes multiple content types for the file field to verify
handling of comma-separated content types in encoding.

### Example Usage

<!-- UsageSnippet language="csharp" operationID="postFileWithEncoding" method="post" path="/fileWithEncoding" -->
```csharp
using Speakeasy.OpenAPI;
using Speakeasy.OpenAPI.Models;

var sdk = new SDK();

var res = await sdk.Tag1.PostFileWithEncodingAsync(body: new PostFileWithEncodingRequest() {
    File = new PostFileWithEncodingFile() {
        FileName = "example.file",
        Content = System.IO.File.ReadAllBytes("example.file"),
    },
});

// handle response
```

### Parameters

| Parameter                                                                                                                                                                                                                        | Type                                                                                                                                                                                                                             | Required                                                                                                                                                                                                                         | Description                                                                                                                                                                                                                      |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `body`                                                                                                                                                                                                                           | [PostFileWithEncodingRequest](../../PostFileWithEncodingRequest.md)                                                                                                                                                              | :heavy_check_mark:                                                                                                                                                                                                               | N/A                                                                                                                                                                                                                              |
| `options`                                                                                                                                                                                                                        | `PostFileWithEncodingOptions`                                                                                                                                                                                                    | :heavy_minus_sign:                                                                                                                                                                                                               | Optional parameters.                                                                                                                                                                                                             |
| `options.Timeout`                                                                                                                                                                                                                | *TimeSpan?*                                                                                                                                                                                                                      | :heavy_minus_sign:                                                                                                                                                                                                               | The deadline of each attempt, covering the request and the reading of its response (the whole stream for server-sent events). Null uses the SDK timeout, then the API's default; Timeout.InfiniteTimeSpan disables the deadline. |
| `cancellationToken`                                                                                                                                                                                                              | *CancellationToken*                                                                                                                                                                                                              | :heavy_minus_sign:                                                                                                                                                                                                               | An optional cancellation token to signal when the operation should be aborted.                                                                                                                                                   |

### Response

**[PostFileWithEncodingResponse](../..//PostFileWithEncodingResponse.md)**

### Errors

| Error Type       | Status Code      | Content Type     |
| ---------------- | ---------------- | ---------------- |
| ErrorsError      | 415              | application/json |
| SDKException     | 4XX, 5XX         | \*/\*            |