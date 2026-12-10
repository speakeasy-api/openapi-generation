package org.openapis.quaternary.openapi;

import com.fasterxml.jackson.databind.JsonMappingException;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.exc.InvalidTypeIdException;
import com.fasterxml.jackson.databind.exc.MismatchedInputException;
import org.junit.jupiter.api.Test;
import org.openapis.quaternary.openapi.models.operations.GetMalformedErrorResponseResponse;
import org.openapis.quaternary.openapi.models.operations.GetMalformedErrorResponseResponseBody;
import org.openapis.quaternary.openapi.models.operations.Shape;
import org.openapis.quaternary.openapi.models.operations.SmartUnionEmptyStringRequestBody;
import org.openapis.quaternary.openapi.models.operations.SmartUnionPrefersFewerUnmatchedFieldsRequestBody;
import org.openapis.quaternary.openapi.models.shared.Car;
import org.openapis.quaternary.openapi.models.shared.ImplicitConversionStringOrInteger;
import org.openapis.quaternary.openapi.models.shared.SimpleObject;
import org.openapis.quaternary.openapi.models.shared.SmartUnionEmptyStringObjectA;
import org.openapis.quaternary.openapi.models.shared.SmartUnionEmptyStringObjectB;
import org.openapis.quaternary.openapi.models.shared.SmartUnionFewerUnmatchedA;
import org.openapis.quaternary.openapi.models.shared.SmartUnionFewerUnmatchedB;
import org.openapis.quaternary.openapi.models.shared.Vehicle;
import org.openapis.quaternary.openapi.utils.Deserializers;
import org.openapis.quaternary.openapi.utils.JSON;

import java.time.LocalDate;
import java.time.OffsetDateTime;
import java.time.ZoneOffset;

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
}
