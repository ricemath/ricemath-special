<?php

declare(strict_types=1);

namespace RiceMath\Special;

use FFI;

/** Whole-column calls: one call into the C library for many rows. */
final class Batch
{
    /** The number of a table function, by its C name without the prefix, for example `ln_gamma`. */
    public static function functionId(string $name): int
    {
        $ffi = Native::ffi();
        $id = $ffi->new('int32_t[1]');
        $code = $ffi->rm_special_function_id($name, $id);
        if ($code !== 0) {
            throw new SpecialException(ErrorKind::InvalidInput, "Unknown table function: $name", $code, null, 'name');
        }
        return $id[0];
    }

    /** The number of table functions. */
    public static function count(): int
    {
        return Native::ffi()->rm_special_function_count();
    }

    /** The number of input columns of a table function. */
    public static function arity(int $function): int
    {
        return Native::ffi()->rm_special_function_arity($function);
    }

    /** The name of a table function. */
    public static function name(int $function): string
    {
        $ffi = Native::ffi();
        $buffer = $ffi->new('char[128]');
        $ffi->rm_special_function_name($function, $buffer, 128);
        return FFI::string($buffer);
    }

    /**
     * Calculate a function for every row.
     *
     * @param string|int $function a name or a number from functionId
     * @param list<list<float|int>> $columns one list for each input; a list of 1 value is used for every row
     */
    public static function call(string|int $function, array $columns): BatchResult
    {
        $ffi = Native::ffi();
        $id = is_string($function) ? self::functionId($function) : $function;
        $rows = 1;
        foreach ($columns as $column) {
            $rows = max($rows, count($column));
        }
        $inputs = $ffi->new('double*[' . max(count($columns), 1) . ']');
        $keep = [];
        foreach (array_values($columns) as $i => $column) {
            $c = $ffi->new('double[' . $rows . ']');
            for ($r = 0; $r < $rows; $r++) {
                $c[$r] = (float) $column[count($column) === 1 ? 0 : $r];
            }
            $keep[] = $c;
            $inputs[$i] = $ffi->cast('double*', $c);
        }
        $out = $ffi->new('double[' . $rows . ']');
        $outputs = $ffi->new('double*[1]');
        $outputs[0] = $ffi->cast('double*', $out);
        $status = $ffi->new('int32_t[' . $rows . ']');
        $code = $ffi->rm_special_call_batch($id, $rows, count($columns), $inputs, 1, $outputs, $status);
        if ($code !== 0) {
            throw new SpecialException(ErrorKind::tryFrom($code) ?? ErrorKind::UnknownError, "Batch call failed with status $code", $code);
        }
        return new BatchResult(Native::list($out, $rows), Native::list($status, $rows));
    }
}
