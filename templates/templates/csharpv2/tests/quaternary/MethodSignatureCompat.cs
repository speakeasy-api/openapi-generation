#nullable enable
using System.Threading.Tasks;
using Company.Product.Feature.Subnamespace;
using Company.Product.Feature.Subnamespace.Models.Operations;

public static partial class Compat
{
    public static Task<RequestBodyPostMultipleContentTypesSplitParamJsonResponse> RequestBodyPostMultipleContentTypesSplitParamJsonAsync(
        IRequestBodies requestBodies,
        RequestBodyPostMultipleContentTypesSplitParamJsonRequestBody requestBody,
        string paramStr
    ) => requestBodies.RequestBodyPostMultipleContentTypesSplitParamJsonAsync(paramStr: paramStr, body: requestBody);

    public static Task<EchoOptionalJsonQueryResponse> EchoOptionalJsonQueryAsync(SDK sdk, UnknownFieldsQueryFilter filter) =>
        sdk.EchoOptionalJsonQueryAsync(new() { Filter = filter });
}
