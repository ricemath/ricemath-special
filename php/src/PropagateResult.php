<?php

declare(strict_types=1);

namespace RiceMath\Special;

/** The result of a propagate call: the measured result and the partial derivatives. */
final readonly class PropagateResult
{
    /** @param list<float> $gradient */
    public function __construct(public MeasuredResult $result, public array $gradient)
    {
    }
}
