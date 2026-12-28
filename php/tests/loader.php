<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Special\ErrorKind;
use RiceMath\Special\Native;
use RiceMath\Special\SpecialException;

$good = getenv('RICEMATH_SPECIAL_LIB');
check(is_string($good) && is_file($good), 'RICEMATH_SPECIAL_LIB must name the built library');
// A bad path in RICEMATH_SPECIAL_LIB: the loader goes on to the next place, and names every place.
putenv('RICEMATH_SPECIAL_LIB=/nonexistent/libricemath_special_capi.so');
$libDir = dirname(__DIR__) . '/lib/';
$haveLocal = glob($libDir . 'libricemath_special_capi.*') !== [];
try {
    Native::load();
    check($haveLocal, 'the loader found a library that is not there');
} catch (SpecialException $e) {
    check($e->kind === ErrorKind::Library, 'loader error kind');
    $text = $e->getMessage();
    check(str_contains($text, '/nonexistent/libricemath_special_capi.so'), 'the message names RICEMATH_SPECIAL_LIB: ' . $text);
    check(str_contains($text, 'lib'), 'the message names php/lib');
    check(str_contains($text, 'libricemath_special_capi'), 'the message names the system search');
}
// A good path is used first.
putenv('RICEMATH_SPECIAL_LIB=' . $good);
check(Native::load()->rm_special_function_count() > 0, 'the library from RICEMATH_SPECIAL_LIB works');
echo "loader ok\n";
