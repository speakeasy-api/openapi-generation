#nullable enable
using System.Threading.Tasks;
using No_Security.API;
using No_Security.API.Models.Operations;

public static partial class Compat
{
    public static Task<EchoOptionalJsonQueryResponse> EchoOptionalJsonQueryAsync(SDK sdk, UnknownFieldsQueryFilter filter) =>
        sdk.EchoOptionalJsonQueryAsync(filter);
}
