package io.github.leoheco.serlog.slf4j;

import io.github.leoheco.serlog.Serlog;
import java.util.Map;
import java.util.concurrent.Callable;
import java.util.function.Supplier;
import org.slf4j.MDC;

/// Propagates SLF4J MDC and serlog scoped fields across threads, virtual threads, and Kotlin coroutine dispatchers.
public final class MdcContext {
    private MdcContext() {}

    /// Captures an immutable snapshot of the current SLF4J MDC map.
    public static Map<String, String> capture() {
        var ctx = MDC.getCopyOfContextMap();
        return ctx == null || ctx.isEmpty() ? Map.of() : Map.copyOf(ctx);
    }

    /// Replaces the current SLF4J MDC with `next` and returns the previous snapshot for [#restore].
    public static Map<String, String> swap(Map<String, String> next) {
        var prev = capture();
        restore(next);
        return prev;
    }

    /// Restores the SLF4J MDC to `snapshot`, clearing it when empty.
    public static void restore(Map<String, String> snapshot) {
        if (snapshot == null || snapshot.isEmpty()) MDC.clear();
        else MDC.setContextMap(snapshot);
    }

    /// Opens an `AutoCloseable` scope that installs `ctx` in SLF4J MDC and restores the previous MDC on close.
    public static AutoCloseable scope(Map<String, String> ctx) {
        var prev = swap(ctx);
        return () -> restore(prev);
    }

    /// Runs `fn` with `ctx` installed in both SLF4J MDC and [Serlog#bind].
    public static void withMdc(Map<String, String> ctx, Runnable fn) {
        var prev = swap(ctx);
        try {
            Serlog.bind(ctx, fn);
        } finally {
            restore(prev);
        }
    }

    /// Runs `fn` with `ctx` installed in both SLF4J MDC and [Serlog#bind], returning its result.
    public static <T> T withMdc(Map<String, String> ctx, Supplier<T> fn) {
        var prev = swap(ctx);
        try {
            return Serlog.bind(ctx, fn::get);
        } finally {
            restore(prev);
        }
    }

    /// Wraps `fn` with the caller thread's current SLF4J MDC snapshot.
    public static Runnable wrap(Runnable fn) {
        var captured = capture();
        return () -> withMdc(captured, fn);
    }

    /// Wraps `fn` with the caller thread's current SLF4J MDC snapshot.
    public static <T> Callable<T> wrap(Callable<T> fn) {
        var captured = capture();
        return () -> {
            var prev = swap(captured);
            try {
                return Serlog.bind(captured, fn::call);
            } finally {
                restore(prev);
            }
        };
    }
}
