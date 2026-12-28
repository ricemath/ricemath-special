<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Special\ErrorKind;
use RiceMath\Special\Measured;
use RiceMath\Special\Meta;
use RiceMath\Special\Special;
use RiceMath\Special\SpecialException;

try {
    Special::beta(2.0, -1.0);
    check(false, 'beta(2, -1) gave no error');
} catch (SpecialException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'kind ' . $e->kind->name);
    check($e->field === 'b', 'field ' . $e->field);
    check($e->reason !== '' && str_contains($e->getMessage(), $e->reason), 'the message names the reason');
    check($e->argumentPosition === 1, 'argument position');
    check($e->status === 1 + 256 * 2, 'status ' . $e->status);
    check(Meta::errorKind($e->status) === 1, 'error kind of the status');
}
try {
    Special::erfU(new Measured(0.5, -1.0));
    check(false, 'a negative deviation gave no error');
} catch (SpecialException $e) {
    check($e->kind === ErrorKind::InvalidInput && $e->field === 'std_dev', 'std_dev error: ' . $e->getMessage());
}
try {
    Special::erfInv(1.5);
    check(false, 'erfInv(1.5) gave no error');
} catch (SpecialException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'erfInv kind');
}
$ok = Special::gamma(5.0);
check(abs($ok - 24.0) < 1e-12, 'gamma(5)');
check(Meta::version() !== '', 'version');
echo "errors ok\n";
