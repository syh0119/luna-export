package com.syh.luna.core;

import java.util.LinkedHashMap;
import java.util.Map;

/** Flattened entry pairs preserve the host's insertion order. Image bytes use their low 8 bits. */
public final class Metadata {
    private Metadata() {}

    private static LinkedHashMap<String,String> entries(String[] pairs) {
        if ((pairs.length & 1) != 0) throw new IllegalArgumentException("incomplete tag entry");
        LinkedHashMap<String,String> map = new LinkedHashMap<>();
        for (int i = 0; i < pairs.length; i += 2) {
            map.put(pairs[i], pairs[i+1]);
        }
        return map;
    }

    public static String[] normalize(String[] pairs) {
        Map<String,String> normalized = Tags.normTags(entries(pairs));
        String[] out = new String[2 * normalized.size()];
        int i = 0;
        for (Map.Entry<String,String> entry : normalized.entrySet()) {
            out[i++] = entry.getKey();
            out[i++] = entry.getValue();
        }
        return out;
    }

    public static int[] comments(String[] pairs) {
        byte[] bytes = Tags.vorbisComment(entries(pairs));
        int[] result = new int[bytes.length];
        for (int i = 0; i < result.length; i++) result[i] = bytes[i] & 255;
        return result;
    }

    public static int[] image(int[] raw) {
        byte[] bytes = new byte[raw.length];
        for (int i = 0; i < bytes.length; i++) bytes[i] = (byte) raw[i];
        Object[] info = Tags.imageInfo(bytes);
        int kind = "image/png".equals(info[0]) ? 2 : ("image/jpeg".equals(info[0]) ? 1 : 0);
        return new int[]{kind, (int) info[1], (int) info[2], (int) info[3], (int) info[4]};
    }
}
