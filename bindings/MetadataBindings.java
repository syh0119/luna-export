package com.syh.luna.core;

import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.concurrent.atomic.AtomicLong;
import java.util.function.BiPredicate;
import java.util.function.Supplier;
import rustanything.LunaMetadataNative;

public final class MetadataBindings {
    private MetadataBindings() {}
    private static final String MODE = System.getProperty("luna.metadata.mode", "old");
    private static final boolean ACTIVE = "new".equals(MODE) || "shadow".equals(MODE);
    public static final AtomicLong nativeCalls = new AtomicLong();
    public static final AtomicLong mismatches = new AtomicLong();

    private static <T> T run(Supplier<T> host, Supplier<T> rust, BiPredicate<T,T> equal) {
        T next;
        try {
            next = rust.get();
            nativeCalls.incrementAndGet();
        } catch (LinkageError | RuntimeException unavailable) {
            return host.get();
        }
        if ("new".equals(MODE)) return next;
        T prior = host.get();
        if (!equal.test(prior, next)) mismatches.incrementAndGet();
        return prior;
    }

    private static String[] pairs(Map<String,String> tags, boolean normalize) {
        if (tags == null || tags instanceof java.util.IdentityHashMap) return null;
        ArrayList<String> items = new ArrayList<>();
        for (Map.Entry<String,String> e : tags.entrySet()) {
            String k = e.getKey(), v = e.getValue();
            // Only the original runtime knows its Unicode case mapping version.
            if (k == null || v == null || (normalize && !StandardCharsets.US_ASCII.newEncoder().canEncode(k))
                    || !StandardCharsets.UTF_8.newEncoder().canEncode(k)
                    || !StandardCharsets.UTF_8.newEncoder().canEncode(v)) return null;
            items.add(k);
            items.add(v);
        }
        return items.toArray(new String[0]);
    }

    public static LinkedHashMap<String,String> normTags(Map<String,String> tags) {
        String[] input = ACTIVE ? pairs(tags, true) : null;
        if (input == null) return Tags.normTags(tags);
        return run(() -> Tags.normTags(tags), () -> {
            String[] fields = LunaMetadataNative.call_normalize(input);
            LinkedHashMap<String,String> out = new LinkedHashMap<>();
            for (int i = 0; i < fields.length; i += 2) out.put(fields[i], fields[i+1]);
            return out;
        }, (a, b) -> new ArrayList<>(a.entrySet()).equals(new ArrayList<>(b.entrySet())));
    }

    public static byte[] vorbisComment(Map<String,String> tags) {
        String[] input = ACTIVE ? pairs(tags, false) : null;
        if (input == null) return Tags.vorbisComment(tags);
        return run(() -> Tags.vorbisComment(tags), () -> {
            int[] encoded = LunaMetadataNative.call_comments(input);
            byte[] bytes = new byte[encoded.length];
            for (int i = 0; i < encoded.length; i++) bytes[i] = (byte)encoded[i];
            return bytes;
        }, Arrays::equals);
    }

    public static Object[] imageInfo(byte[] bytes) {
        // The int[] wire makes a full-size image expensive. Leave large images in Java.
        if (!ACTIVE || bytes == null || bytes.length > 65536) return Tags.imageInfo(bytes);
        return run(() -> Tags.imageInfo(bytes), () -> {
            int[] input = new int[bytes.length];
            for (int i = 0; i < bytes.length; i++) input[i] = bytes[i] & 255;
            int[] out = LunaMetadataNative.call_image(input);
            String[] types = {"application/octet-stream", "image/jpeg", "image/png"};
            return new Object[]{types[out[0]], out[1], out[2], out[3], out[4]};
        }, Arrays::equals);
    }
}
