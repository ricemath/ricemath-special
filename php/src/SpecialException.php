<?php

declare(strict_types=1);

namespace RiceMath\Special;

/** The one exception of the package. It copies every field of the C error detail. */
final class SpecialException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        string $message,
        public readonly int $status = 0,
        public readonly ?int $argumentPosition = null,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly int $detailCode = 0,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
    ) {
        parent::__construct($message);
    }
}
