package com.tyndalehouse.step.core.exceptions;

public class StepInternalException extends RuntimeException {
    public StepInternalException(String message) {
        super(message);
    }

    public StepInternalException(String message, Throwable cause) {
        super(message, cause);
    }
}
