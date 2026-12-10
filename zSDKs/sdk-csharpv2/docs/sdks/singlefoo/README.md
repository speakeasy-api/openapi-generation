# NamespaceTests.SingleFoo

## Overview

### Available Operations

* [GetSingleNamespaceFooPet](#getsinglenamespacefoopet) - Get Single Namespace Foo Pet
* [CreateSingleNamespaceFooPet](#createsinglenamespacefoopet) - Create Single Namespace Foo Pet

## GetSingleNamespaceFooPet

This endpoint tests using a single component from the foo namespace.
No import aliasing should be needed since there's no conflict within this group.

### Example Usage

<!-- UsageSnippet language="csharp" operationID="getSingleNamespaceFooPet" method="get" path="/singleNamespace/foo/pet" -->
```csharp
using Speakeasy.OpenAPI;

var sdk = new SDK();

var res = await sdk.NamespaceTests.SingleFoo.GetSingleNamespaceFooPetAsync();

// handle response
```

### Parameters

| Parameter                                                                                                                                                                                                                        | Type                                                                                                                                                                                                                             | Required                                                                                                                                                                                                                         | Description                                                                                                                                                                                                                      |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `options`                                                                                                                                                                                                                        | `GetSingleNamespaceFooPetOptions`                                                                                                                                                                                                | :heavy_minus_sign:                                                                                                                                                                                                               | Optional parameters.                                                                                                                                                                                                             |
| `options.Timeout`                                                                                                                                                                                                                | *TimeSpan?*                                                                                                                                                                                                                      | :heavy_minus_sign:                                                                                                                                                                                                               | The deadline of each attempt, covering the request and the reading of its response (the whole stream for server-sent events). Null uses the SDK timeout, then the API's default; Timeout.InfiniteTimeSpan disables the deadline. |
| `cancellationToken`                                                                                                                                                                                                              | *CancellationToken*                                                                                                                                                                                                              | :heavy_minus_sign:                                                                                                                                                                                                               | An optional cancellation token to signal when the operation should be aborted.                                                                                                                                                   |

### Response

**[GetSingleNamespaceFooPetResponse](../..//GetSingleNamespaceFooPetResponse.md)**

### Errors

| Error Type   | Status Code  | Content Type |
| ------------ | ------------ | ------------ |
| SDKException | 4XX, 5XX     | \*/\*        |

## CreateSingleNamespaceFooPet

This endpoint tests creating a component in the foo namespace.
No import aliasing should be needed since there's no conflict within this group.

### Example Usage

<!-- UsageSnippet language="csharp" operationID="createSingleNamespaceFooPet" method="post" path="/singleNamespace/foo/pet" -->
```csharp
using Speakeasy.OpenAPI;

var sdk = new SDK();

var res = await sdk.NamespaceTests.SingleFoo.CreateSingleNamespaceFooPetAsync(body: new Speakeasy.OpenAPI.Models.Foo.Pet() {
    Id = "pet-foo-123",
    Name = "Fluffy",
    Species = "cat",
});

// handle response
```

### Parameters

| Parameter                                                                                                                                                                                                                        | Type                                                                                                                                                                                                                             | Required                                                                                                                                                                                                                         | Description                                                                                                                                                                                                                      |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `body`                                                                                                                                                                                                                           | [Speakeasy.OpenAPI.Models.Foo.Pet](../../Foo/Pet.md)                                                                                                                                                                             | :heavy_check_mark:                                                                                                                                                                                                               | N/A                                                                                                                                                                                                                              |
| `options`                                                                                                                                                                                                                        | `CreateSingleNamespaceFooPetOptions`                                                                                                                                                                                             | :heavy_minus_sign:                                                                                                                                                                                                               | Optional parameters.                                                                                                                                                                                                             |
| `options.Timeout`                                                                                                                                                                                                                | *TimeSpan?*                                                                                                                                                                                                                      | :heavy_minus_sign:                                                                                                                                                                                                               | The deadline of each attempt, covering the request and the reading of its response (the whole stream for server-sent events). Null uses the SDK timeout, then the API's default; Timeout.InfiniteTimeSpan disables the deadline. |
| `cancellationToken`                                                                                                                                                                                                              | *CancellationToken*                                                                                                                                                                                                              | :heavy_minus_sign:                                                                                                                                                                                                               | An optional cancellation token to signal when the operation should be aborted.                                                                                                                                                   |

### Response

**[CreateSingleNamespaceFooPetResponse](../..//CreateSingleNamespaceFooPetResponse.md)**

### Errors

| Error Type   | Status Code  | Content Type |
| ------------ | ------------ | ------------ |
| SDKException | 4XX, 5XX     | \*/\*        |