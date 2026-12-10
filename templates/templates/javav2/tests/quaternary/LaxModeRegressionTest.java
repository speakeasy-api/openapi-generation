package org.openapis.quaternary.openapi;

import com.fasterxml.jackson.annotation.JsonCreator;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.fasterxml.jackson.core.type.TypeReference;
import com.fasterxml.jackson.databind.DeserializationFeature;
import com.fasterxml.jackson.databind.JsonMappingException;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import java.math.BigDecimal;
import java.math.BigInteger;
import java.util.List;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;
import org.openapis.quaternary.openapi.models.errors.APIException;
import org.openapis.quaternary.openapi.models.operations.Data;
import org.openapis.quaternary.openapi.models.operations.Shape;
import org.openapis.quaternary.openapi.models.operations.GetMalformedErrorResponseResponseBody;
import org.openapis.quaternary.openapi.models.operations.SmartUnionEmptyStringRequestBody;
import org.openapis.quaternary.openapi.models.operations.SmartUnionNestedUnionVsFlatStructRequestBody;
import org.openapis.quaternary.openapi.models.operations.SmartUnionNestedVsFlatOuterA;
import org.openapis.quaternary.openapi.models.operations.UnionBigIntStrDecimalRequestBody;
import org.openapis.quaternary.openapi.models.shared.ArrObjValue;
import org.openapis.quaternary.openapi.models.shared.BooleanSerializationTest;
import org.openapis.quaternary.openapi.models.shared.ComplexNumberTypes;
import org.openapis.quaternary.openapi.models.shared.ImplicitConversionStringOrInteger;
import org.openapis.quaternary.openapi.models.shared.ObjectWithNullableInteger;
import org.openapis.quaternary.openapi.models.shared.SmartUnionEmptyStringObjectB;
import org.openapis.quaternary.openapi.models.shared.SmartUnionFewerUnmatchedA;
import org.openapis.quaternary.openapi.models.shared.SmartUnionNestedStructsA;
import org.openapis.quaternary.openapi.models.shared.SmartUnionNestedVsFlatInnerZ;
import org.openapis.quaternary.openapi.models.shared.SmartUnionOpenEnumsCat;
import org.openapis.quaternary.openapi.utils.BigIntegerString;
import org.openapis.quaternary.openapi.utils.Deserializers;
import org.openapis.quaternary.openapi.utils.JSON;
import org.openapis.quaternary.openapi.utils.OpenapiJacksonModule;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertInstanceOf;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;

/** Regression cases for the generated Java quaternary SDK with laxMode enabled. */
class LaxModeRegressionTest {
    private final ObjectMapper mapper = JSON.getMapper();

    @Test
    void rejectsFractionalCountOnTheGeneratedResponse() {
        assertThrows(JsonMappingException.class, () ->
                mapper.readValue("{\"count\":5.7}", GetMalformedErrorResponseResponseBody.class));
    }

    @Test
    void acceptsAnIntegralDecimalStringOnTheGeneratedResponse() throws Exception {
        assertEquals(5L, mapper.readValue("{\"count\":\"5.0\"}",
                GetMalformedErrorResponseResponseBody.class).count());
    }

    @Test
    void optOutRejectsQuotedNumbersOnTheGeneratedResponse() {
        assertThrows(JsonMappingException.class, () ->
                mapper.readerFor(GetMalformedErrorResponseResponseBody.class)
                        .withAttribute(Deserializers.LAX_COERCION, false)
                        .readValue("{\"count\":\"5\"}"));
    }

    @Test
    void rejectsNumericBooleansOnTheGeneratedModel() {
        assertThrows(JsonMappingException.class, () -> mapper.readValue(
                "{\"name\":\"example\",\"isEnabled\":true,\"isActive\":1}", BooleanSerializationTest.class));
    }

    @Test
    void rejectsFractionalBigIntegersOnTheGeneratedModel() {
        assertThrows(JsonMappingException.class, () ->
                mapper.readValue("{\"bigint\":1.7}", ComplexNumberTypes.class));
    }

    @ParameterizedTest
    @ValueSource(strings = {"{}", "{\"count\":null}"})
    void optOutKeepsPrimitiveCreatorFieldsRequired(String json) {
        assertThrows(JsonMappingException.class, () ->
                mapper.readerFor(GetMalformedErrorResponseResponseBody.class)
                        .withAttribute(Deserializers.LAX_COERCION, false)
                        .readValue(json));
    }

    @Test
    void preservesArbitraryPrecisionAndStringFormattedFields() throws Exception {
        String digits = "12345678901234567890123456789";
        String decimal = digits + ".00000000000000001";
        String json = "{\"bigint\":\"" + digits + ".0\",\"decimal\":\"" + decimal + "\"}";
        ComplexNumberTypes numbers = mapper.readValue(json, ComplexNumberTypes.class);
        assertEquals(new BigInteger(digits), numbers.bigint());
        assertEquals(new BigDecimal(decimal), numbers.decimal());
        String wire = "{\"bigint\":" + digits + ",\"bigintStr\":\"" + digits + "\",\"decimal\":" + decimal
                + ",\"decimalStr\":\"" + decimal + "\",\"float64Str\":\"1\",\"int64Str\":\"1\"}";
        ComplexNumberTypes strict = mapper.readerFor(ComplexNumberTypes.class)
                .withAttribute(Deserializers.LAX_COERCION, false).readValue(wire);
        assertEquals(new BigInteger(digits), strict.bigintStr());
        assertEquals(new BigDecimal(decimal), strict.decimalStr());
    }

    @Test
    void sdkCallRejectsAnUnconvertibleNumericField() {
        assertThrows(APIException.class, () -> SDK.builder().build().errors()
                .getMalformedErrorResponse(Shape.WRONG_TYPE, 200L));
    }

    @Test
    void nestedUnionCoercesTheSameTypedMemberAsAStandaloneRead() throws Exception {
        String data = "{\"z\":5}";
        SmartUnionNestedVsFlatInnerZ direct = assertInstanceOf(SmartUnionNestedVsFlatInnerZ.class,
                mapper.readValue(data, Data.class).value());
        Object value = mapper.readValue("{\"data\":" + data + "}",
                SmartUnionNestedUnionVsFlatStructRequestBody.class).value();
        SmartUnionNestedVsFlatOuterA outer = assertInstanceOf(SmartUnionNestedVsFlatOuterA.class, value);
        assertEquals("5", direct.z());
        assertEquals(direct, assertInstanceOf(SmartUnionNestedVsFlatInnerZ.class, outer.data().value()));
    }

    @Test
    void prefersThePopulatedUnionMemberToAnExplicitNullDefault() throws Exception {
        Object value = mapper.readValue("{\"a\":null,\"b\":5}", SmartUnionEmptyStringRequestBody.class).value();
        assertEquals("5", assertInstanceOf(SmartUnionEmptyStringObjectB.class, value).b());
    }

    @ParameterizedTest
    @ValueSource(strings = {"true", "{}", "[1]"})
    void unmatchedStringEncodedBigIntegerUnionRetainsTheOriginalJson(String json) throws Exception {
        Object value = mapper.readValue(json, UnionBigIntStrDecimalRequestBody.class).value();
        assertEquals(mapper.readTree(json), assertInstanceOf(JsonNode.class, value));
    }

    @Test
    void nestedStringEncodedNumbersHonorTheReaderMode() throws Exception {
        var type = new TypeReference<List<BigIntegerString>>() {};
        var reader = mapper.readerFor(type).withAttribute(Deserializers.LAX_COERCION, false);
        assertThrows(JsonMappingException.class, () -> reader.readValue("[5]"));
        List<BigIntegerString> exact = reader.readValue("[\"5\"]");
        assertEquals(BigInteger.valueOf(5), exact.get(0).value());
        assertEquals(BigInteger.valueOf(5), mapper.readValue("[5.0]", type).get(0).value());
    }

    @Test
    void overflowingLongCandidateAllowsAStringCandidate() throws Exception {
        String number = "9223372036854775808";
        assertEquals(number, mapper.readValue(number, ImplicitConversionStringOrInteger.class).value());
    }

    @Test
    void preservesNestedDecimalValuesWhenStringifyingAnObject() throws Exception {
        String number = "1.00000000000000000000001";
        String body = "{\"foo\":\"ok\",\"bar\":{\"value\":" + number + "}}";
        String json = mapper.readValue(body, SmartUnionFewerUnmatchedA.class).bar();
        BigDecimal result = new ObjectMapper()
                .enable(DeserializationFeature.USE_BIG_DECIMAL_FOR_FLOATS)
                .readTree(json).get("value").decimalValue();
        assertEquals(0, new BigDecimal(number).compareTo(result));
    }

    static class ApplicationModel {
        final String alias;

        @JsonCreator
        ApplicationModel(@JsonProperty("alias") String alias) {
            this.alias = alias;
        }
    }

    @Test
    void registeringTheSdkModulePreservesUnrelatedOptionalCreatorProperties() throws Exception {
        assertNull(new ObjectMapper().readValue("{}", ApplicationModel.class).alias);
        ObjectMapper applicationMapper = new ObjectMapper().registerModule(new OpenapiJacksonModule());
        assertNull(applicationMapper.readValue("{}", ApplicationModel.class).alias);
    }

    @ParameterizedTest
    @ValueSource(classes = {SmartUnionOpenEnumsCat.class, SmartUnionNestedStructsA.class, ArrObjValue.class})
    void independentlyRejectsEachMissingRequiredNonScalar(Class<?> model) {
        assertThrows(JsonMappingException.class, () -> mapper.readValue("{}", model));
    }

    @ParameterizedTest
    @ValueSource(strings = {"{}", "{\"value\":null}"})
    void nullableIntegersKeepTheirNullValue(String json) throws Exception {
        assertNull(mapper.readValue(json, ObjectWithNullableInteger.class).value());
    }
}
