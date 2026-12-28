<?php

declare(strict_types=1);

namespace RiceMath\Special;

/** The result of a whole-column call: a value and a status for each row. */
final readonly class BatchResult
{
    /**
     * @param list<float> $values NaN for a bad row
     * @param list<int> $status 0 is good, 1 invalid input, 2 no value, 3 no convergence
     */
    public function __construct(public array $values, public array $status)
    {
    }
}
