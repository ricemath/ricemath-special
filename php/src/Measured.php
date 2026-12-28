<?php

declare(strict_types=1);

namespace RiceMath\Special;

/** A value with its standard deviation, in the unit of the value. */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
    }

    /** A value with no deviation. */
    public static function exact(float $value): self
    {
        return new self($value, 0.0);
    }
}
