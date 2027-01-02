package com.tyndalehouse.step.core.service.jsword;

import org.crosswire.jsword.book.Book;
import org.crosswire.jsword.book.BookMetaData;
import org.crosswire.jsword.book.Books;
import org.crosswire.jsword.versification.Versification;
import org.crosswire.jsword.versification.system.Versifications;

public class JSwordVersificationService {
    public Book getBookFromVersion(String version) {
        return Books.installed().getBook(version);
    }

    public Versification getVersificationForVersion(Book book) {
        return Versifications.instance().getVersification(
                (String) book.getBookMetaData().getProperty(BookMetaData.KEY_VERSIFICATION));
    }

    /** What STEP's augmentation service asks: its Hebrew Bible and its ESV. */
    public Versification getVersificationForVersion(String version) {
        return Versifications.instance().getVersification("ESV".equals(version) ? "NRSV" : "MT");
    }
}
