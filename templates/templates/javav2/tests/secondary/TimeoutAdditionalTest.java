package org.openapis.secondary.openapi;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.io.InputStream;
import java.io.InterruptedIOException;
import java.io.UncheckedIOException;
import java.net.SocketTimeoutException;
import java.time.Duration;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.TimeUnit;

import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.Timeout;
import org.openapis.secondary.openapi.models.errors.APIException;
import org.openapis.secondary.openapi.models.operations.CancelledRequestResponse;
import org.openapis.secondary.openapi.models.operations.CancelledRequestWithOperationTimeoutResponse;
import org.openapis.secondary.openapi.models.operations.JsonResponse;
import org.openapis.secondary.openapi.models.components.JsonEvent;
import org.openapis.secondary.openapi.utils.EventStream;
import org.openapis.secondary.openapi.utils.HTTPClient;
import org.openapis.secondary.openapi.utils.Headers;
import org.openapis.secondary.openapi.utils.transport.HttpRequest;
import org.openapis.secondary.openapi.utils.transport.HttpResponse;

/**
 * Timeouts on the okhttp arm. The resolved timeout is applied to the OkHttp
 * call, which bounds the whole exchange and fails with an
 * InterruptedIOException rather than the JDK client's HttpTimeoutException.
 */
public class TimeoutAdditionalTest {

    private static void assertTimedOut(Throwable thrown) {
        Throwable cause = thrown;
        while (cause != null && !(cause instanceof InterruptedIOException)) {
            cause = cause.getCause();
        }
        assertNotNull(cause, "expected an InterruptedIOException in the cause chain: " + thrown);
    }

    @Test
    @Timeout(value = 15, unit = TimeUnit.SECONDS)
    public void testTimeoutOverrideIsRespected() throws Exception {
        SDK s = SDK.builder().build();

        assertTimedOut(assertThrows(RuntimeException.class, () -> {
            s.cancellation().cancelledRequest()
                .seconds(3L)
                .timeout(Duration.ofMillis(1000))
                .call();
        }));

        CancelledRequestResponse res = s.cancellation().cancelledRequest()
            .seconds(1L)
            .timeout(Duration.ofSeconds(5))
            .call();
        assertEquals(200, res.statusCode());
    }

    @Test
    @Timeout(value = 15, unit = TimeUnit.SECONDS)
    public void testSdkDefaultAndOperationExtensionTimeouts() throws Exception {
        SDK s = SDK.builder().timeout(Duration.ofMillis(1000)).build();
        assertTimedOut(assertThrows(RuntimeException.class, () -> {
            s.cancellation().cancelledRequest().seconds(3L).call();
        }));

        SDK plain = SDK.builder().build();
        assertTimedOut(assertThrows(RuntimeException.class, () -> {
            plain.cancellation().cancelledRequestWithOperationTimeout().seconds(3L).call();
        }));

        CancelledRequestWithOperationTimeoutResponse res = plain.cancellation().cancelledRequestWithOperationTimeout()
            .seconds(2L)
            .timeout(Duration.ofSeconds(5))
            .call();
        assertEquals(200, res.statusCode());

        SDK withDefault = SDK.builder().timeout(Duration.ofSeconds(5)).build();
        CancelledRequestWithOperationTimeoutResponse sdkDefault = withDefault.cancellation()
            .cancelledRequestWithOperationTimeout()
            .seconds(2L)
            .call();
        assertEquals(200, sdkDefault.statusCode());
    }

    @Test
    @Timeout(value = 15, unit = TimeUnit.SECONDS)
    public void testTimeoutBoundsTheResponseBody() throws Exception {
        SDK s = SDK.builder().timeout(Duration.ofMillis(1500)).build();

        JsonResponse res = s.eventstreams().json()
                .header("event-interval-ms", "1000")
                .call();
        long started = System.nanoTime();
        assertTimedOut(assertThrows(RuntimeException.class, () -> {
            try (EventStream<JsonEvent> events = res.events()) {
                events.stream().forEach(x -> { });
            }
        }));
        assertTrue(System.nanoTime() - started < TimeUnit.SECONDS.toNanos(3), "body read was not cut at the timeout");

        long asyncStarted = System.nanoTime();
        assertTimedOut(assertThrows(RuntimeException.class, () -> {
            try (EventStream<JsonEvent> events = s.toAsync().eventstreams().json()
                    .header("event-interval-ms", "1000")
                    .call()
                    .get(10, TimeUnit.SECONDS)) {
                for (JsonEvent event : events) {
                }
            }
        }));
        assertTrue(System.nanoTime() - asyncStarted < TimeUnit.SECONDS.toNanos(3), "async body read was not cut at the timeout");
    }

    @Test
    @Timeout(value = 30, unit = TimeUnit.SECONDS)
    public void testTimeoutSurfacesWhileReadingAnErrorBody() throws Exception {
        SDK s = SDK.builder().timeout(Duration.ofMillis(1000)).build();

        for (long status : new long[] {400L, 500L}) {
            UncheckedIOException thrown = assertThrows(UncheckedIOException.class, () -> {
                s.errors().statusGetXSpeakeasyErrors()
                    .statusCode(status)
                    .header("body-delay-ms", "3000")
                    .call();
            });
            assertEquals(InterruptedIOException.class, thrown.getCause().getClass(), status + ": " + thrown.getCause());

            ExecutionException async = assertThrows(ExecutionException.class, () -> {
                s.toAsync().errors().statusGetXSpeakeasyErrors()
                    .statusCode(status)
                    .header("body-delay-ms", "3000")
                    .call()
                    .get(10, TimeUnit.SECONDS);
            });
            assertEquals(UncheckedIOException.class, async.getCause().getClass(), status + ": " + async.getCause());
            assertEquals(InterruptedIOException.class, async.getCause().getCause().getClass(), status + ": " + async.getCause());
        }
    }

    @Test
    @Timeout(value = 30, unit = TimeUnit.SECONDS)
    public void testCustomClientSocketTimeoutKeepsTheApiError() throws Exception {
        SocketTimeoutException readTimeout = new SocketTimeoutException("read timed out");

        SDK defaultError = SDK.builder().client(new FailingBodyClient(400, readTimeout)).build();
        APIException sync400 = assertThrows(APIException.class, () -> {
            defaultError.errors().statusGetXSpeakeasyErrors().statusCode(400L).call();
        });
        assertEquals(400, sync400.code());
        assertTrue(sync400.body().isEmpty(), "body: " + sync400.body());
        ExecutionException async400 = assertThrows(ExecutionException.class, () -> {
            defaultError.toAsync().errors().statusGetXSpeakeasyErrors().statusCode(400L).call().get(10, TimeUnit.SECONDS);
        });
        assertEquals(APIException.class, async400.getCause().getClass(), "cause: " + async400.getCause());
        assertEquals(400, ((APIException) async400.getCause()).code());
        assertTrue(((APIException) async400.getCause()).body().isEmpty(), "body: " + async400.getCause());

        SDK typedError = SDK.builder().client(new FailingBodyClient(500, readTimeout)).build();
        org.openapis.secondary.openapi.models.errors.Error sync500 =
                assertThrows(org.openapis.secondary.openapi.models.errors.Error.class, () -> {
                    typedError.errors().statusGetXSpeakeasyErrors().statusCode(500L).call();
                });
        assertEquals(500, sync500.code());
        assertSame(readTimeout, sync500.deserializationException().orElseThrow());
        ExecutionException async500 = assertThrows(ExecutionException.class, () -> {
            typedError.toAsync().errors().statusGetXSpeakeasyErrors().statusCode(500L).call().get(10, TimeUnit.SECONDS);
        });
        assertEquals(org.openapis.secondary.openapi.models.errors.Error.class, async500.getCause().getClass(),
                "cause: " + async500.getCause());
        org.openapis.secondary.openapi.models.errors.Error asyncTyped =
                (org.openapis.secondary.openapi.models.errors.Error) async500.getCause();
        assertEquals(500, asyncTyped.code());
        assertSame(readTimeout, asyncTyped.deserializationException().orElseThrow());
    }

    private static final class FailingBodyClient implements HTTPClient {
        private final int status;
        private final IOException failure;

        FailingBodyClient(int status, IOException failure) {
            this.status = status;
            this.failure = failure;
        }

        @Override
        public HttpResponse<InputStream> send(HttpRequest request) {
            return new HttpResponse<>(request, status, new Headers().add("Content-Type", "application/json"),
                    new InputStream() {
                        @Override
                        public int read() throws IOException {
                            throw failure;
                        }
                    });
        }

        @Override
        public CompletableFuture<HttpResponse<InputStream>> sendAsync(HttpRequest request) {
            return CompletableFuture.completedFuture(send(request));
        }
    }
}
