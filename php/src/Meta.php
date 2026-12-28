<?php

declare(strict_types=1);

namespace RiceMath\Special;

use FFI;

/** Version, error kind and note text of the C library. */
final class Meta
{
    /** The kind number (1 to 8) of a status code, or 0 for success. */
    public static function errorKind(int $code): int
    {
        return Native::ffi()->rm_special_error_kind($code);
    }

    /** The name of the kind of a status code, as the C library writes it. */
    public static function errorKindName(int $code): string
    {
        return FFI::string(Native::ffi()->rm_special_error_kind_name($code));
    }

    /** The version of the C library. */
    public static function version(): string
    {
        return FFI::string(Native::ffi()->rm_special_version());
    }

    /** The text of a note of an uncertain result. */
    public static function noteText(int $note): string
    {
        return FFI::string(Native::ffi()->rm_special_note_text($note));
    }
}
