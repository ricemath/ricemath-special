function test_docs(document)
    % TEST_DOCS Check the documented script, output and complete function list.
    % Copyright (c) 2026 Kevin J. Rice
    root = fullfile(fileparts(mfilename('fullpath')), '..', '..');
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fullfile(root, 'matlab', 'examples', 'example.m');
    example = regexp(document, '```matlab\n([^`]+)```', 'tokens', 'once');
    assert(~isempty(example), 'missing MATLAB example block');
    assert(example{1}, fileread(script));
    marker = '<!-- expected output of matlab/examples/example.m -->';
    start = strfind(document, marker);
    assert(numel(start), 1);
    tail = document(start:end);
    [first, ~, ~, ~, output] = regexp(tail, '```text\n([^`]+)```', 'once');
    assert(~isempty(first), 'missing expected output block');
    expected = strsplit(output{1}, '\n');
    actual = strsplit(evalc('eval(fileread(script))'), '\n');
    line = sum(document(1:start + first - 2) == sprintf('\n')) + 2;
    for k = 1:max(numel(expected), numel(actual))
        assert(k <= numel(actual) && k <= numel(expected) && ...
               strcmp(actual{k}, expected{k}), ...
               sprintf('docs/matlab.md line %d: example output differs', line + k - 1));
    end
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, names] = system(['python3 -I "' generator '" --list']);
    assert(status, 0);
    names = strsplit(strtrim(names), '\n');
    % The distribution functions are documented by SPECIAL-DISTRIBUTION-FUNCTIONS-FORTRAN-COBOL-PERL.
    pending = {'chi2_cdf', 'chi2_sf', 'chi_square_quantile', 'chi_square_quantile_upper', ...
               'poisson_cdf', 'poisson_sf', 'student_t_sf', 'student_t_ppf', ...
               'student_t_two_sided_quantile', 'gamma_dist_cdf', 'gamma_dist_sf', ...
               'gamma_dist_quantile', 'f_quantile', 'f_quantile_upper', 'binomial_sf', ...
               'neg_binomial_cdf'};
    names = names(~ismember(names, pending));
    for k = 1:numel(names)
        assert(~isempty(strfind(document, ['ricemath.special.' names{k} '('])), names{k});
    end
    pattern = '<!-- function example -->\n```matlab\n([^`]+)```\n```text\n([^`]+)```';
    blocks = regexp(document, pattern, 'tokens');
    assert(numel(blocks) >= numel(names) - 1, 'missing function examples');
    for k = 1:numel(blocks)
        code = blocks{k}{1};
        assert(strcmp(evalc('eval(code)'), blocks{k}{2}), ...
               sprintf('function example %d differs: %s', k, strtrim(code)));
    end
end

%!test
%! % Given the document, when checked, then code, output and API names agree.
%! test_docs();

%!test
%! % Given a changed output line, when checked, then the document line is named.
%! root = fullfile(fileparts(which('test_docs')), '..', '..');
%! document = fileread(fullfile(root, 'docs', 'matlab.md'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! start = strfind(document, marker);
%! first = strfind(document(start:end), sprintf('```text\n'));
%! start = start + first + numel(sprintf('```text\n')) - 1;
%! line = sum(document(1:start - 1) == sprintf('\n')) + 1;
%! document = [document(1:start - 1) 'changed ' document(start:end)];
%! try
%!   test_docs(document);
%!   error('test_docs:missed', 'changed output was accepted');
%! catch err
%!   assert(err.message, sprintf('docs/matlab.md line %d: example output differs', line));
%! end
