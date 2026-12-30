package com.tyndalehouse.step.core.utils;

import org.crosswire.jsword.book.Book;

/** The language tests of STEP's JSwordUtils. */
public final class JSwordUtils {
    public static boolean isAncientBook(Book book) {
        return isAncientHebrewBook(book) || isAncientGreekBook(book);
    }

    public static boolean isAncientHebrewBook(Book book) {
        String code = book.getLanguage().getCode();
        return ("he".equals(code) || "hbo".equals(code)) && !"HebModern".equals(book.getInitials());
    }

    public static boolean isAncientGreekBook(Book book) {
        return "grc".equals(book.getLanguage().getCode());
    }
}
