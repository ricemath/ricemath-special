<?php

declare(strict_types=1);

// Every function of the C headers needs a call in php/src or a line in php/not-in-this-package.tsv.
require __DIR__ . '/bootstrap.php';

/** Return the C function names of the header files. */
function header_names(string $dir): array
{
    $names = [];
    foreach (glob($dir . '/*.h') ?: [] as $file) {
        $text = preg_replace('~/\*.*?\*/~s', '', (string) file_get_contents($file));
        preg_match_all('/\b(rm_special_[a-z0-9_]+)\s*\(/', (string) $text, $m);
        foreach ($m[1] as $name) {
            $names[$name] = true;
        }
    }
    return array_keys($names);
}

/** Return the names that have no call and no reason. */
function missing(array $names, string $source, array $reasons): array
{
    $out = [];
    foreach ($names as $name) {
        $called = preg_match('/->' . preg_quote($name, '/') . '\(/', $source) === 1;
        if (!$called && !isset($reasons[$name])) {
            $out[] = $name;
        }
    }
    return $out;
}

$root = dirname(__DIR__, 2);
$names = header_names($root . '/capi/include');
check($names !== [], 'no function name found in the C headers');
$source = '';
foreach (glob(dirname(__DIR__) . '/src/*.php') ?: [] as $file) {
    $source .= file_get_contents($file);
}
$reasons = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
    if ($line[0] === '#') {
        continue;
    }
    [$name, $reason] = explode("\t", $line, 2) + [1 => ''];
    check(trim($reason) !== '', "no reason for $name in not-in-this-package.tsv");
    $reasons['rm_special_' . $name] = $reason;
}
$bad = missing($names, $source, $reasons);
check($bad === [], 'no PHP call and no reason for: ' . implode(', ', $bad));
// A function that the package does not know must be named by the check.
$fake = missing([...$names, 'rm_special_fake_function_for_the_test'], $source, $reasons);
check($fake === ['rm_special_fake_function_for_the_test'], 'the check does not name a missing function');
echo 'coverage: ', count($names), " functions checked, ", count($reasons), " with a reason\n";
