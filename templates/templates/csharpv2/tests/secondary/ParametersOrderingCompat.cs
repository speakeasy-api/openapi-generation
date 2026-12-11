#nullable enable
using System.Threading.Tasks;
using HoistedSecurity;
using HoistedSecurity.Models.Operations;

public static partial class Compat
{
    public static Task<FlatParametersOrderingRes> FlatParametersOrderingAsync(
        IParameters parameters,
        string requiredHeaderParam,
        bool requiredQueryParam,
        FlatParametersOrderingRequestBody requestBody
    ) => parameters.FlatParametersOrderingAsync(requiredQueryParam, requiredHeaderParam, requestBody);

    public static Task<FlatParametersOrderingRes> FlatParametersOrderingAsync(
        IParameters parameters,
        string requiredHeaderParam,
        bool requiredQueryParam,
        FlatParametersOrderingRequestBody requestBody,
        string requiredPathParam,
        bool? optionalHeaderParam,
        long? optionalQueryParam
    ) => parameters.FlatParametersOrderingAsync(
        requiredQueryParam,
        requiredHeaderParam,
        requestBody,
        new()
        {
            RequiredPathParam = requiredPathParam,
            OptionalQueryParam = optionalQueryParam,
            OptionalHeaderParam = optionalHeaderParam,
        }
    );

    public static Task<FlatParametersOrderingUsingOptionalRequestBodyRes> FlatParametersOrderingUsingOptionalRequestBodyAsync(
        IParameters parameters,
        string requiredHeaderParam,
        bool requiredQueryParam
    ) => parameters.FlatParametersOrderingUsingOptionalRequestBodyAsync(requiredQueryParam, requiredHeaderParam);

    public static Task<FlatParametersOrderingUsingOptionalRequestBodyRes> FlatParametersOrderingUsingOptionalRequestBodyAsync(
        IParameters parameters,
        string requiredHeaderParam,
        bool requiredQueryParam,
        string requiredPathParam,
        bool? optionalHeaderParam,
        long? optionalQueryParam,
        FlatParametersOrderingUsingOptionalRequestBodyRequestBody? requestBody
    ) => parameters.FlatParametersOrderingUsingOptionalRequestBodyAsync(
        requiredQueryParam,
        requiredHeaderParam,
        new()
        {
            RequiredPathParam = requiredPathParam,
            OptionalQueryParam = optionalQueryParam,
            OptionalHeaderParam = optionalHeaderParam,
            Body = requestBody,
        }
    );
}
