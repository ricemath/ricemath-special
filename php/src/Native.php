<?php

declare(strict_types=1);

namespace RiceMath\Special;

use FFI;

/** Load the C library and move data between PHP and C. */
final class Native
{
    private static ?FFI $ffi = null;

    /** The loaded library. It loads one time. */
    public static function ffi(): FFI
    {
        return self::$ffi ??= self::load();
    }

    /** Load the library: RICEMATH_SPECIAL_LIB, then php/lib/, then the system search. */
    public static function load(): FFI
    {
        $file = match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_special_capi.dylib',
            'Windows' => 'ricemath_special_capi.dll',
            default => 'libricemath_special_capi.so',
        };
        $tried = [];
        $env = getenv('RICEMATH_SPECIAL_LIB');
        if (is_string($env) && $env !== '') {
            $tried[] = $env;
        }
        $tried[] = dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR . $file;
        $tried[] = $file;
        $header = (string) file_get_contents(__DIR__ . '/declarations.h');
        $errors = [];
        foreach ($tried as $path) {
            if (str_contains($path, DIRECTORY_SEPARATOR) && !is_file($path)) {
                $errors[] = "$path: no such file";
                continue;
            }
            try {
                return FFI::cdef($header, $path);
            } catch (\Throwable $e) {
                $errors[] = "$path: " . $e->getMessage();
            }
        }
        throw new SpecialException(
            ErrorKind::Library,
            'The C library was not found. Tried: ' . implode('; ', $errors)
            . '. Set RICEMATH_SPECIAL_LIB, copy the library to php/lib/, or install it on the system path.',
        );
    }

    /** Throw a SpecialException when the status is not 0. */
    public static function check(int $code, \FFI\CData $detail): void
    {
        if ($code === 0) {
            return;
        }
        $kindNumber = $code & 0xFF;
        $kind = ErrorKind::tryFrom($kindNumber) ?? ErrorKind::UnknownError;
        $position = $code > 255 ? intdiv($code, 256) - 1 : null;
        $field = FFI::string($detail->field);
        $reason = FFI::string($detail->reason);
        $text = $kind->name . ' (status ' . $code . ')'
            . ($position === null ? '' : ", argument $position")
            . ($field === '' ? '' : ", field $field")
            . ($reason === '' ? '' : ": $reason");
        throw new SpecialException(
            $kind,
            $text,
            $code,
            $position,
            $field,
            $reason,
            (int) $detail->code,
            (int) $detail->set,
            (int) $detail->expected,
            (int) $detail->found,
            (int) $detail->index,
            (float) $detail->expected_value,
            (float) $detail->found_value,
        );
    }

    /** Make a C measured value from a Measured. */
    public static function measured(FFI $ffi, Measured $m, string $type): \FFI\CData
    {
        $c = $ffi->new($type);
        $c->value = $m->value;
        $c->std_dev = $m->stdDev;
        return $c;
    }

    /**
     * Make a C array of measured values.
     *
     * @param list<Measured> $items
     */
    public static function measuredArray(FFI $ffi, array $items, string $type): \FFI\CData
    {
        $c = $ffi->new($type . '[' . max(count($items), 1) . ']');
        foreach (array_values($items) as $i => $m) {
            $c[$i]->value = $m->value;
            $c[$i]->std_dev = $m->stdDev;
        }
        return $c;
    }

    /**
     * Make a C array of numbers; null stays null.
     *
     * @param list<float|int>|null $items
     */
    public static function numbers(FFI $ffi, string $type, ?array $items, ?int $size = null): ?\FFI\CData
    {
        if ($items === null) {
            return null;
        }
        $size ??= count($items);
        $c = $ffi->new($type . '[' . max($size, 1) . ']');
        foreach (array_values($items) as $i => $v) {
            $c[$i] = $v;
        }
        return $c;
    }

    /**
     * Read a C array as a PHP list.
     *
     * @return list<float|int>
     */
    public static function list(\FFI\CData $c, int $size): array
    {
        $out = [];
        for ($i = 0; $i < $size; $i++) {
            $out[] = $c[$i];
        }
        return $out;
    }

    /** Make a MeasuredResult from a C out structure. */
    public static function result(\FFI\CData $out): MeasuredResult
    {
        $note = (int) $out->note;
        return new MeasuredResult((float) $out->value, (float) $out->std_dev, $note, Meta::noteText($note));
    }

    /** Make a PropagateResult from the C out structure and the gradient. */
    public static function propagate(\FFI\CData $out, \FFI\CData $gradient, int $count): PropagateResult
    {
        /** @var list<float> $g */
        $g = self::list($gradient, $count);
        return new PropagateResult(self::result($out), $g);
    }
}
