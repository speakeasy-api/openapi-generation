package org.openapis.quaternary.openapi;

import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.exc.InvalidTypeIdException;
import com.fasterxml.jackson.databind.exc.MismatchedInputException;
import org.junit.jupiter.api.Test;
import org.openapis.quaternary.openapi.models.shared.Car;
import org.openapis.quaternary.openapi.models.shared.ImplicitConversionStringOrInteger;
import org.openapis.quaternary.openapi.models.shared.Vehicle;
import org.openapis.quaternary.openapi.utils.Deserializers;
import org.openapis.quaternary.openapi.utils.JSON;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertInstanceOf;
import static org.junit.jupiter.api.Assertions.assertThrows;

/**
 * Quaternary sets forwardCompatibleUnionsByDefault: false, so the Vehicle
 * discriminated union is generated CLOSED: no UnknownVehicle fallback class.
 * It also sets laxMode: lax, so scalars are coerced on deserialization.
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
}
