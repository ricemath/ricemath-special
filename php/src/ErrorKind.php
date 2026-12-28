<?php

declare(strict_types=1);

namespace RiceMath\Special;

/** The kind of an error. The numbers 1 to 8 are the kinds of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NoConvergence = 3;
    case NullPointer = 4;
    case Panic = 5;
    case UnknownError = 6;
    case InvalidCorrelation = 7;
    case Unavailable = 8;
    /** The C library was not found or not loaded. */
    case Library = 100;
}
