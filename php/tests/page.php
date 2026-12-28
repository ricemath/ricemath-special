<?php

declare(strict_types=1);

// The page php/README.md: its example runs and gives the output on the page; every function is on it.
require __DIR__ . '/bootstrap.php';

$root = dirname(__DIR__, 2);
$page = (string) file_get_contents($root . '/php/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says: in preparation');
foreach (['Maven Central', 'Packagist', 'NuGet', 'composer require ricemath'] as $word) {
    check(!str_contains($page, $word), "the page names $word");
}
check(preg_match('/^```php\n(.*?)^```$/ms', $page, $code) === 1, 'no php example on the page');
check(preg_match('/^Output:\n\n```text\n(.*?)^```$/ms', $page, $want) === 1, 'no output block on the page');

// Run the example in a folder with a small autoload file that loads the package from php/src.
$dir = $root . '/target/php/example';
is_dir($dir . '/vendor') || mkdir($dir . '/vendor', 0777, true);
file_put_contents($dir . '/vendor/autoload.php', '<?php spl_autoload_register(static function (string $c): void {'
    . ' $p = "RiceMath\\\\Special\\\\"; if (str_starts_with($c, $p)) { require_once ' . var_export($root . '/php/src/', true)
    . ' . substr($c, strlen($p)) . ".php"; } });');
file_put_contents($dir . '/Example.php', $code[1]);
$run = proc_open([PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=E_ALL', '-d', 'display_errors=stderr', $dir . '/Example.php'],
    [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes);
$out = (string) stream_get_contents($pipes[1]);
$err = (string) stream_get_contents($pipes[2]);
$status = proc_close($run);
check($status === 0, "the example exits with $status: $err");
check($err === '', "the example wrote a message: $err");
check($out === $want[1], "the output of the example differs.\nGot:\n$out\nWant:\n$want[1]");

// Every function of the headers is on the page: by its base name in the table.
$text = '';
foreach (glob($root . '/capi/include/*.h') ?: [] as $file) {
    $text .= (string) preg_replace('~/\*.*?\*/~s', '', (string) file_get_contents($file));
}
preg_match_all('/\brm_special_([a-z0-9_]+)\s*\(/', $text, $m);
$count = 0;
foreach (array_unique($m[1]) as $name) {
    $base = preg_replace('/(_u)?(_propagate)?(_f32)?$/', '', $name);
    $found = str_contains($page, "`$name`") || str_contains($page, "`$base`");
    check($found, "the function $name is not on the page");
    $count++;
}
echo "page ok: example output matches, $count functions on the page\n";
