function failures = run_tests()
    % RUN_TESTS Run test() on every test_*.m file next to this file.
    %   FAILURES = run_tests() returns the number of failed tests (0 when all pass).
    %
    %   Outputs:
    %     failures  non-negative integer count
    %
    %   Errors: none.
    %
    % Copyright (c) 2026 Kevin J. Rice

    here = fileparts(mfilename('fullpath'));
    files = dir(fullfile(here, 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [~, name] = fileparts(files(k).name);
        [passed, total] = test(name, 'quiet');
        failed = (total - passed) + double(total == 0);
        if failed > 0
            printf('%s: %d failure(s) (%d/%d passed)\n', name, failed, passed, total);
            test(name, 'verbose');
        end
        failures = failures + failed;
    end
    printf('run_tests: %d failure(s)\n', failures);
end
