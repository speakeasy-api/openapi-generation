# ErrorType1

An error of type one.


## Fields

These are the fields of `ErrorType1Payload`, which `ErrorType1` exposes as its `Payload` property, for example `error.Payload.Code`.

| Field                             | Type                              | Required                          | Description                       | Example                           |
| --------------------------------- | --------------------------------- | --------------------------------- | --------------------------------- | --------------------------------- |
| `Code`                            | *string?*                         | :heavy_minus_sign:                | Error code                        |                                   |
| `Error`                           | *string*                          | :heavy_check_mark:                | N/A                               |                                   |
| `Message`                         | *long*                            | :heavy_check_mark:                | Error message                     | 1001                              |
| `HttpMeta`                        | [HTTPMetadata](./HTTPMetadata.md) | :heavy_check_mark:                | N/A                               |                                   |