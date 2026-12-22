package org.openapis.quaternary.openapi;

import com.fasterxml.jackson.annotation.JsonCreator;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.fasterxml.jackson.core.type.TypeReference;
import com.fasterxml.jackson.databind.DeserializationFeature;
import com.fasterxml.jackson.databind.JsonMappingException;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.annotation.JsonDeserialize;
import com.fasterxml.jackson.databind.annotation.JsonPOJOBuilder;
import com.fasterxml.jackson.databind.exc.InvalidTypeIdException;
import com.fasterxml.jackson.databind.exc.MismatchedInputException;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;
import org.openapis.quaternary.openapi.models.errors.APIException;
import org.openapis.quaternary.openapi.models.operations.Data;
import org.openapis.quaternary.openapi.models.operations.GetMalformedErrorResponseResponse;
import org.openapis.quaternary.openapi.models.operations.GetMalformedErrorResponseResponseBody;
import org.openapis.quaternary.openapi.models.operations.Shape;
import org.openapis.quaternary.openapi.models.operations.SmartUnionEmptyStringRequestBody;
import org.openapis.quaternary.openapi.models.operations.SmartUnionNestedUnionVsFlatStructRequestBody;
import org.openapis.quaternary.openapi.models.operations.SmartUnionNestedVsFlatOuterA;
import org.openapis.quaternary.openapi.models.operations.SmartUnionPrefersFewerUnmatchedFieldsRequestBody;
import org.openapis.quaternary.openapi.models.operations.SmartUnionThreeWayFieldDiscriminationRequestBody;
import org.openapis.quaternary.openapi.models.operations.UnionBigIntStrDecimalRequestBody;
import org.openapis.quaternary.openapi.models.shared.ArrObjValue;
import org.openapis.quaternary.openapi.models.shared.BooleanSerializationTest;
import org.openapis.quaternary.openapi.models.shared.Car;
import org.openapis.quaternary.openapi.models.shared.ComplexNumberArrays;
import org.openapis.quaternary.openapi.models.shared.ComplexNumberMaps;
import org.openapis.quaternary.openapi.models.shared.ComplexNumberTypes;
import org.openapis.quaternary.openapi.models.shared.ImplicitConversionStringOrInteger;
import org.openapis.quaternary.openapi.models.shared.ObjectWithNullableInteger;
import org.openapis.quaternary.openapi.models.shared.SimpleObject;
import org.openapis.quaternary.openapi.models.shared.SmartUnionEmptyStringObjectA;
import org.openapis.quaternary.openapi.models.shared.SmartUnionEmptyStringObjectB;
import org.openapis.quaternary.openapi.models.shared.SmartUnionFewerUnmatchedA;
import org.openapis.quaternary.openapi.models.shared.SmartUnionFewerUnmatchedB;
import org.openapis.quaternary.openapi.models.shared.SmartUnionNestedStructsA;
import org.openapis.quaternary.openapi.models.shared.SmartUnionNestedVsFlatInnerZ;
import org.openapis.quaternary.openapi.models.shared.SmartUnionOpenEnumsCat;
import org.openapis.quaternary.openapi.models.shared.SmartUnionThreeWayB;
import org.openapis.quaternary.openapi.models.shared.Vehicle;
import org.openapis.quaternary.openapi.utils.BigIntegerString;
import org.openapis.quaternary.openapi.utils.Deserializers;
import org.openapis.quaternary.openapi.utils.JSON;
import org.openapis.quaternary.openapi.utils.OpenapiJacksonModule;

import java.math.BigDecimal;
import java.math.BigInteger;
import java.time.LocalDate;
import java.time.OffsetDateTime;
import java.time.ZoneOffset;
import java.util.List;
import java.util.Map;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertInstanceOf;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;

/**
 * Quaternary sets forwardCompatibleUnionsByDefault: false, so the Vehicle
 * discriminated union is generated CLOSED: no UnknownVehicle fallback class.
 * It also sets laxMode: lax, so scalars are coerced on deserialization and
 * required scalar fields that are missing or null take their zero value.
 *
 * Open-behavior counterparts live in primary's OpenUnionAdditionalTest.
 */
public class UnionsAdditionalTest {

    // Primary counterpart (open behavior): open-union-known-variant
    @Test
    void testClosedUnionKnownVariantParses() throws Exception {
        Vehicle car = JSON.getMapper().readValue(
                "{\"vehicleType\":\"car\",\"wheelsType\":\"four\"}",
                Vehicle.class);
        assertInstanceOf(Car.class, car);
        assertEquals("car", car.vehicleType());
    }

    // Primary counterpart (open behavior): open-union-unknown-discriminator
    @Test
    void testClosedUnionUnknownDiscriminatorThrows() {
        assertThrows(InvalidTypeIdException.class, () -> JSON.getMapper().readValue(
                "{\"vehicleType\":\"spaceship\",\"thrust\":9000}",
                Vehicle.class));
    }

    // Primary counterpart (open behavior): open-union-embedded (artifact presence)
    @Test
    void testOpenUnionArtifactsAbsent() {
        assertThrows(ClassNotFoundException.class, () ->
                Class.forName("org.openapis.quaternary.openapi.models.shared.UnknownVehicle"));
        assertThrows(ClassNotFoundException.class, () ->
                Class.forName("org.openapis.quaternary.openapi.utils.UnknownType"));
    }

    @Test
    void testLaxModeCoercesScalars() throws Exception {
        ObjectMapper m = JSON.getMapper();

        assertEquals(true, m.readValue("\"true\"", Boolean.class));
        assertEquals(false, m.readValue("\"FALSE\"", Boolean.class));
        assertThrows(MismatchedInputException.class, () -> m.readValue("\"yes\"", Boolean.class));
        assertThrows(MismatchedInputException.class, () -> m.readValue("1", Boolean.class));

        assertEquals(5, m.readValue("\"5\"", Integer.class));
        assertEquals(5, m.readValue("5.0", Integer.class));
        assertThrows(MismatchedInputException.class, () -> m.readValue("5.7", Integer.class));
        assertThrows(MismatchedInputException.class, () -> m.readValue("\"3000000000\"", Integer.class));
        assertThrows(MismatchedInputException.class, () -> m.readValue("\"abc\"", Integer.class));
        assertThrows(MismatchedInputException.class, () -> m.readValue("\"\"", Integer.class));
        assertEquals(3000000000L, m.readValue("\"3000000000\"", Long.class));

        assertEquals(1.5d, m.readValue("\"1.5\"", Double.class));
        assertEquals(2.5f, m.readValue("\"2.5\"", Float.class));
        assertThrows(MismatchedInputException.class, () -> m.readValue("\"NaN\"", Double.class));

        assertEquals("123", m.readValue("123", String.class));
        assertEquals("1.50", m.readValue("1.50", String.class));
        assertEquals("true", m.readValue("true", String.class));
        assertEquals("{\"a\":[1,2]}", m.readValue("{\"a\": [1, 2]}", String.class));
    }

    @Test
    void testLaxModeCanBeDisabledPerRead() {
        assertThrows(MismatchedInputException.class, () -> JSON.getMapper()
                .readerFor(Boolean.class)
                .withAttribute(Deserializers.LAX_COERCION, false)
                .readValue("\"true\""));
    }

    @Test
    void testLaxModeUnionPrefersExactMember() throws Exception {
        ObjectMapper m = JSON.getMapper();

        assertEquals("5", m.readValue("\"5\"", ImplicitConversionStringOrInteger.class).value());
        assertEquals(5L, m.readValue("5", ImplicitConversionStringOrInteger.class).value());
        assertEquals("true", m.readValue("true", ImplicitConversionStringOrInteger.class).value());
    }

    @Test
    void testLaxModeDefaultsMissingRequiredScalars() throws Exception {
        ObjectMapper m = JSON.getMapper();

        SmartUnionFewerUnmatchedA missing = m.readValue("{}", SmartUnionFewerUnmatchedA.class);
        assertEquals("", missing.foo());
        assertEquals("", missing.bar());

        SmartUnionFewerUnmatchedA explicitNull = m.readValue("{\"foo\":null,\"bar\":\"x\"}",
                SmartUnionFewerUnmatchedA.class);
        assertEquals("", explicitNull.foo());
        assertEquals("x", explicitNull.bar());

        SimpleObject o = m.readValue(
                "{\"any\":\"any\",\"enum\":\"one\",\"int32Enum\":55,\"intEnum\":1,\"num\":null}",
                SimpleObject.class);
        assertEquals("", o.str());
        assertEquals(false, o.bool());
        assertEquals(0L, o.int_());
        assertEquals(0, o.int32());
        assertEquals(0d, o.num());
        assertEquals(0f, o.float32());
        assertEquals(LocalDate.of(1970, 1, 1), o.date());
        assertEquals(OffsetDateTime.of(1970, 1, 1, 0, 0, 0, 0, ZoneOffset.UTC), o.dateTime());
        assertNull(o.strOpt());
        assertNull(o.boolOpt());
        assertNull(o.intOptNull());
        assertNull(o.decimalNullableOpt());
    }

    @Test
    void testLaxModeKeepsRequiredNonScalarsRequired() {
        assertThrows(JsonMappingException.class, () -> JSON.getMapper().readValue("{}", SimpleObject.class));
    }

    @Test
    void testLaxModeRequiredDefaultsCanBeDisabledPerRead() {
        assertThrows(JsonMappingException.class, () -> JSON.getMapper()
                .readerFor(SmartUnionFewerUnmatchedA.class)
                .withAttribute(Deserializers.LAX_COERCION, false)
                .readValue("{}"));
        assertThrows(JsonMappingException.class, () -> JSON.getMapper()
                .readerFor(SmartUnionFewerUnmatchedA.class)
                .withAttribute(Deserializers.LAX_COERCION, false)
                .readValue("{\"foo\":null,\"bar\":\"x\"}"));
    }

    @Test
    void testLaxModeUnionPrefersExactMemberOverDefaultedMember() throws Exception {
        ObjectMapper m = JSON.getMapper();

        assertInstanceOf(SmartUnionEmptyStringObjectB.class,
                m.readValue("{\"b\":\"x\"}", SmartUnionEmptyStringRequestBody.class).value());
        assertInstanceOf(SmartUnionEmptyStringObjectA.class,
                m.readValue("{\"a\":\"\"}", SmartUnionEmptyStringRequestBody.class).value());
        assertInstanceOf(SmartUnionFewerUnmatchedB.class,
                m.readValue("{\"foo\":\"x\"}", SmartUnionPrefersFewerUnmatchedFieldsRequestBody.class).value());
    }

    @Test
    void testLaxModeUnionDefaultsOnlyWhenNoMemberMatches() throws Exception {
        ObjectMapper m = JSON.getMapper();

        Object fewest = m.readValue("{}", SmartUnionPrefersFewerUnmatchedFieldsRequestBody.class).value();
        assertInstanceOf(SmartUnionFewerUnmatchedB.class, fewest);
        assertEquals("", ((SmartUnionFewerUnmatchedB) fewest).foo());

        Object coerced = m.readValue("{\"b\":5}", SmartUnionEmptyStringRequestBody.class).value();
        assertInstanceOf(SmartUnionEmptyStringObjectB.class, coerced);
        assertEquals("5", ((SmartUnionEmptyStringObjectB) coerced).b());
    }

    @Test
    void testLaxModeResponseWithMissingRequiredField() throws Exception {
        SDK s = SDK.builder().build();

        GetMalformedErrorResponseResponse res = s.errors().getMalformedErrorResponse()
                .statusCode(200L)
                .shape(Shape.MISSING_REQUIRED)
                .call();
        GetMalformedErrorResponseResponseBody body = res.object();
        assertNotNull(body);
        assertEquals(0L, body.count());
    }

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
        assertThrows(MismatchedInputException.class, () ->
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
    void optOutAcceptsStringFormattedNumbersInsideCollections() throws Exception {
        String digits = "12345678901234567890123456789";
        ComplexNumberArrays arrays = mapper.readerFor(ComplexNumberArrays.class)
                .withAttribute(Deserializers.LAX_COERCION, false)
                .readValue("{\"bigIntStrArray\":[\"" + digits + "\"],\"decimalStrArray\":[\"1.5\"]}");
        assertEquals(List.of(new BigInteger(digits)), arrays.bigIntStrArray());
        assertEquals(List.of(new BigDecimal("1.5")), arrays.decimalStrArray());
        ComplexNumberMaps maps = mapper.readerFor(ComplexNumberMaps.class)
                .withAttribute(Deserializers.LAX_COERCION, false)
                .readValue("{\"bigintStrMap\":{\"a\":\"" + digits + "\"},\"decimalStrMap\":{\"a\":\"1.5\"}}");
        assertEquals(Map.of("a", new BigInteger(digits)), maps.bigintStrMap());
        assertEquals(Map.of("a", new BigDecimal("1.5")), maps.decimalStrMap());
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
    void outOfRangeExponentAllowsTheNextUnionMember() throws Exception {
        Object value = mapper.readValue("\"1e999999\"", UnionBigIntStrDecimalRequestBody.class).value();
        assertEquals(new BigDecimal("1e999999"), value);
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

    @Test
    void breaksPopulatedFieldTiesByCountingCoercions() throws Exception {
        // A declares a,b; B declares a,c; C declares b,c. All three need a
        // conversion, but A would convert both of its fields to strings.
        Object value = mapper.readValue("{\"a\":1,\"b\":2,\"c\":\"three\"}",
                SmartUnionThreeWayFieldDiscriminationRequestBody.class).value();
        assertInstanceOf(SmartUnionThreeWayB.class, value);
    }

    @ParameterizedTest
    @ValueSource(strings = {"-0", "-0.0", "-0e2"})
    void preservesSignedZeroInQuotedFloatingPointValues(String decimal) throws Exception {
        String json = mapper.writeValueAsString(decimal);
        assertEquals(Double.doubleToRawLongBits(-0d), Double.doubleToRawLongBits(mapper.readValue(json, double.class)));
        assertEquals(Float.floatToRawIntBits(-0f), Float.floatToRawIntBits(mapper.readValue(json, float.class)));
    }

    // Large generated models use this Jackson builder contract after exceeding
    // the JVM constructor parameter limit.
    @JsonDeserialize(builder = BuilderRecord.Builder.class)
    static class BuilderRecord {
        final String label;

        BuilderRecord(String label) {
            this.label = java.util.Objects.requireNonNull(label);
        }

        @JsonPOJOBuilder(withPrefix = "")
        public static class Builder {
            private String label;

            @JsonProperty("label")
            @Deserializers.ZeroDefault
            public Builder label(String value) {
                label = java.util.Objects.requireNonNull(value);
                return this;
            }

            public BuilderRecord build() {
                return new BuilderRecord(label);
            }
        }
    }

    @ParameterizedTest
    @ValueSource(strings = {"{}", "{\"label\":null}"})
    void defaultsBuilderPropertiesOnlyWhenTheReaderEnablesLaxMode(String json) throws Exception {
        assertEquals("", mapper.readValue(json, BuilderRecord.class).label);
        assertThrows(JsonMappingException.class, () -> mapper.readerFor(BuilderRecord.class)
                .withAttribute(Deserializers.LAX_COERCION, false).readValue(json));
        assertEquals("present", mapper.readValue("{\"label\":\"present\"}", BuilderRecord.class).label);
        assertThrows(NullPointerException.class, () -> new BuilderRecord.Builder().build());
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

    static class ApplicationCounter {
        @JsonProperty("count")
        int count;
    }

    @Test
    void registeringTheSdkModuleKeepsNullPrimitivesRejected() {
        ObjectMapper applicationMapper = new ObjectMapper().registerModule(new OpenapiJacksonModule());
        assertThrows(MismatchedInputException.class, () ->
                applicationMapper.readValue("{\"count\":null}", ApplicationCounter.class));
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
