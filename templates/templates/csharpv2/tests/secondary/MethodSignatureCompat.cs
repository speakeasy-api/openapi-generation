#nullable enable
using System;
using System.Threading.Tasks;
using HoistedSecurity;
using HoistedSecurity.Models.Operations;

public static partial class Compat
{
    public static Task<PaginationLimitOffsetUnionOutputPageParamsResponse> PaginationLimitOffsetUnionOutputPageParamsAsync(
        IPagination pagination,
        long? page
    ) => pagination.PaginationLimitOffsetUnionOutputPageParamsAsync(new() { Page = page });

    public static Func<ErrorType1RequestBody, SdkCancellationToken, Task> ErrorUnionPostErrorType1Overload(IErrors errors)
    {
        Func<ErrorType1RequestBody, ErrorUnionPostOptions?, SdkCancellationToken, Task> overload = errors.ErrorUnionPostAsync;
        return (body, cancellationToken) => overload(body, null, cancellationToken);
    }
}
