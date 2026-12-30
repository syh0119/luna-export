package com.syh.luna.core;

import java.util.Objects;
import java.util.function.Supplier;
import java.util.concurrent.atomic.AtomicLong;
import rustanything.LunaTagsNative;

/** Optional JNI bridge. Never load the native library on the original path. */
public final class TagsBindings {
    private TagsBindings() {}
    private static final String MODE = System.getProperty("luna.tags.mode", "old");
    private static final boolean ACTIVE = "new".equals(MODE) || "shadow".equals(MODE);
    public static final AtomicLong nativeCalls = new AtomicLong();
    public static final AtomicLong mismatches = new AtomicLong();

    private static boolean wellFormed(String s) {
        if (s == null) return false;
        for (int i = 0; i < s.length(); i++) {
            char ch = s.charAt(i);
            if (Character.isHighSurrogate(ch)) {
                if (++i == s.length() || !Character.isLowSurrogate(s.charAt(i))) return false;
            } else if (Character.isLowSurrogate(ch)) return false;
        }
        return true;
    }

    private static <T> T call(Supplier<T> original, Supplier<T> rust) {
        T result;
        try {
            result = rust.get();
            nativeCalls.incrementAndGet();
        } catch (LinkageError | RuntimeException unavailable) {
            return original.get();
        }
        if ("new".equals(MODE)) return result;
        T expected = original.get();
        if (!Objects.equals(expected, result)) mismatches.incrementAndGet();
        return expected;
    }

    public static String pyStrip(String s) {
        if (!ACTIVE || !wellFormed(s)) return Tags.pyStrip(s);
        return call(() -> Tags.pyStrip(s), () -> LunaTagsNative.call_pyStrip(s));
    }

    public static String collapseWs(String s) {
        if (!ACTIVE || !wellFormed(s)) return Tags.collapseWs(s);
        return call(() -> Tags.collapseWs(s), () -> LunaTagsNative.call_collapseWs(s));
    }

    public static String safe(String s, String fallback) {
        if (!ACTIVE || !wellFormed(s) || !wellFormed(fallback) || s.length() > 120) return Tags.safe(s, fallback);
        return call(() -> Tags.safe(s, fallback), () -> LunaTagsNative.call_safe(s, fallback));
    }

    public static String fixMojibake(String s) {
        if (!ACTIVE || !wellFormed(s)) return Tags.fixMojibake(s);
        return call(() -> Tags.fixMojibake(s), () -> LunaTagsNative.call_fixMojibake(s));
    }

    public static String krcToLrc(String s) {
        if (!ACTIVE || !wellFormed(s)) return Tags.krcToLrc(s);
        return call(() -> Tags.krcToLrc(s), () -> LunaTagsNative.call_krcToLrc(s));
    }
}
