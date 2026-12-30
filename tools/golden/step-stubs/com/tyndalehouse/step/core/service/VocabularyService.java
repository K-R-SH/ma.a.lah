package com.tyndalehouse.step.core.service;

import com.tyndalehouse.step.core.data.EntityDoc;

public interface VocabularyService {
    EntityDoc[] getLexiconDefinitions(String key, String version, String reference);
}
