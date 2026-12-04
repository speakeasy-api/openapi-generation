# RequestTimeoutError

A spec-defined error that collides with the built-in RequestTimeoutError in httpclienterrors.ts


## Fields

These are the fields of `RequestTimeoutErrorPayload`, which `RequestTimeoutError` exposes as its `Payload` property, for example `error.Payload.Code`.

| Field                             | Type                              | Required                          | Description                       |
| --------------------------------- | --------------------------------- | --------------------------------- | --------------------------------- |
| `Code`                            | *long?*                           | :heavy_minus_sign:                | N/A                               |
| `Message`                         | *string?*                         | :heavy_minus_sign:                | N/A                               |
| `HttpMeta`                        | [HTTPMetadata](./HTTPMetadata.md) | :heavy_check_mark:                | N/A                               |