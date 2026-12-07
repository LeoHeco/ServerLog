package io.github.leoheco.serlog;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNull;

import io.github.leoheco.serlog.slf4j.MdcContext;
import java.util.Map;
import java.util.concurrent.Executors;
import org.junit.jupiter.api.Test;
import org.slf4j.MDC;

class MdcContextTest {
    @Test
    void capturesSwapsAndPropagatesAcrossThreads() throws Exception {
        MDC.clear();
        MDC.put("trace_id", "tr-1");
        MDC.put("request_id", "req-9");
        var captured = MdcContext.capture();
        assertEquals(Map.of("trace_id", "tr-1", "request_id", "req-9"), captured);

        try (var pool = Executors.newSingleThreadExecutor()) {
            var got = pool.submit(MdcContext.wrap(() -> MdcContext.capture())).get();
            assertEquals(captured, got);
        }

        var prev = MdcContext.swap(Map.of("trace_id", "tr-2"));
        assertEquals("tr-2", MDC.get("trace_id"));
        assertNull(MDC.get("request_id"));
        MdcContext.restore(prev);
        assertEquals("tr-1", MDC.get("trace_id"));
        assertEquals("req-9", MDC.get("request_id"));
        MDC.clear();
    }
}
