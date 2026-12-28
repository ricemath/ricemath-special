<?php

declare(strict_types=1);

// Replay the reference tables that the Java tests replay, with the same tolerances.
require __DIR__ . '/bootstrap.php';

use RiceMath\Special\Measured;
use RiceMath\Special\Special;

function camel(string $snake): string
{
    return lcfirst(str_replace(' ', '', ucwords(str_replace('_', ' ', $snake))));
}

function close(float $got, float $want, float $rel, float $floor = 1e-300): bool
{
    return abs($got - $want) <= $rel * abs($want) + $floor;
}

/** Replay one table in double ($suffix '') or in float ($suffix 'F32'). */
function replay(string $table, int $minimum, string $suffix, float $valueTol, float $otherTol): int
{
    // A float has a smaller range: a result below the floor is not compared in float.
    $floor = $suffix === '' ? 1e-300 : 1e-20;
    $rows = 0;
    $noData = [];
    foreach (file($table, FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
        if ($line[0] === '#') {
            continue;
        }
        $c = explode("\t", $line);
        if (str_ends_with($c[0], '_u') || str_ends_with($c[0], '_propagate')) {
            continue;
        }
        $xs = explode('|', $c[1]);
        $ds = explode('|', $c[3]);
        $method = camel($c[0]) . 'U' . $suffix;
        check(method_exists(Special::class, $method), "no method $method for $c[0]");
        $params = (new ReflectionMethod(Special::class, $method))->getParameters();
        $args = [];
        $lead = [];
        $measured = [];
        foreach ($xs as $i => $x) {
            $isInt = $ds[$i] === '-';
            $type = (string) $params[$i]->getType();
            if ($isInt) {
                $args[] = $type === 'int' ? (int) $x : Measured::exact((float) $x);
                $lead[] = $type === 'int' ? (int) $x : (float) $x;
            } else {
                $args[] = new Measured((float) $x, 0.01);
                $measured[] = new Measured((float) $x, 0.01);
            }
        }
        $r = Special::$method(...$args);
        $value = (float) $c[2];
        check(close($r->value, $value, $valueTol, $floor), "$c[0]($c[1]) value $r->value vs $value");
        $variance = 0.0;
        foreach ($ds as $d) {
            if ($d !== '-') {
                $variance += ((float) $d * 0.01) ** 2;
            }
        }
        $sd = sqrt($variance);
        check(close($r->stdDev, $sd, $otherTol, $floor), "$c[0]($c[1]) stdDev $r->stdDev vs $sd");
        $pm = camel($c[0]) . 'Propagate' . $suffix;
        if (method_exists(Special::class, $pm)) {
            $pp = (new ReflectionMethod(Special::class, $pm))->getParameters();
            $leadN = 0;
            while ($pp[$leadN]->getName() !== 'in') {
                $leadN++;
            }
            $allMeasured = $leadN !== count($lead);
            $in = $measured;
            if ($allMeasured) {
                $lead = [];
                $in = [];
                foreach ($xs as $i => $x) {
                    $in[] = new Measured((float) $x, $ds[$i] === '-' ? 0.0 : 0.01);
                }
            }
            $p = Special::$pm(...[...$lead, $in]);
            check(count($p->gradient) === count($in), "$c[0] gradient length");
            $k = 0;
            foreach ($ds as $d) {
                if ($d !== '-') {
                    check(close($p->gradient[$k], (float) $d, $otherTol, $floor), "$c[0]($c[1]) gradient $k");
                }
                if ($d !== '-' || $allMeasured) {
                    $k++;
                }
            }
        } else {
            $noData[$c[0]] = 'no propagate call';
        }
        $rows++;
    }
    check($rows >= $minimum, "rows replayed $rows in $table");
    if ($noData !== []) {
        echo 'replay: no gradient replay (no propagate call in the C library): ', implode(', ', array_keys($noData)), "\n";
    }
    return $rows;
}

$data = dirname(__DIR__, 2) . '/tests/data/';
$n = replay($data . 'uncertain_reference.tsv', 100, '', 1e-12, 1e-9);
$n += replay($data . 'uncertain_reference_newer.tsv', 40, '', 1e-12, 1e-9);
echo "replay double: $n rows\n";
// The same tables in float: the tolerance is that of a 24-bit number.
$f = replay($data . 'uncertain_reference.tsv', 100, 'F32', 1e-3, 1e-2);
$f += replay($data . 'uncertain_reference_newer.tsv', 40, 'F32', 1e-3, 1e-2);
echo "replay float: $f rows\n";
echo "replay ok\n";
