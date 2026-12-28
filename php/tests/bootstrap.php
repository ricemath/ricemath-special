<?php

declare(strict_types=1);

// Load the package without Composer. error_reporting(E_ALL) and any message is a failure.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    fwrite(STDERR, "PHP message: $text in $file:$line\n");
    exit(1);
});
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Special\\';
    if (str_starts_with($class, $prefix)) {
        require_once dirname(__DIR__) . '/src/' . substr($class, strlen($prefix)) . '.php';
    }
});

/** Stop the test with exit code 1 and a message when the condition is false. */
function check(bool $ok, string $message): void
{
    if (!$ok) {
        fwrite(STDERR, "FAIL: $message\n");
        exit(1);
    }
}
