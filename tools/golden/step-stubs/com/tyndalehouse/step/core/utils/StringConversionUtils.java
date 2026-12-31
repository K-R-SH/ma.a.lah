package com.tyndalehouse.step.core.utils;

/**
 * {@code getAnyKey} of STEP's StringConversionUtils (BSD-3-Clause, see THIRD-PARTY-NOTICES.md).
 * The accent stripping is not used by the recording.
 */
public final class StringConversionUtils {
    public static String getAnyKey(final String potentialKey) {
        int start = potentialKey.lastIndexOf(':') + 1;
        final char protocol = potentialKey.charAt(start);
        if (protocol == 'G' || protocol == 'H') {
            start++;
        }
        while (start < potentialKey.length() && potentialKey.charAt(start) == '0') {
            start++;
        }
        return potentialKey.substring(start);
    }

    public static String unAccent(final String word) {
        return word;
    }

    public static String unAccent(final String word, final boolean removeDiacritics) {
        return word;
    }

    public static String unAccentLeavingVowels(final String word) {
        return word;
    }
}
