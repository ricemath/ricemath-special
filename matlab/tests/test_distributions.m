function test_distributions()
    % TEST_DISTRIBUTIONS Replay the distribution reference file of tests/data.
    %   Run through run_tests or test('test_distributions').
    % Copyright (c) 2026 Kevin J. Rice
    test('test_distributions');
end

%!test
%! % Given the distribution reference rows, when each is replayed,
%! % then the result is within the tolerance of the row.
%! root = getenv('RICEMATH_SPECIAL_DATA');
%! if isempty(root)
%!   root = fullfile(pwd, 'tests', 'data');
%! end
%! lines = strsplit(strtrim(fileread(fullfile(root, 'distributions', 'distributions.tsv'))), "\n");
%! count = 0;
%! errors = 0;
%! bad = {};
%! for k = 1:numel(lines)
%!   line = lines{k};
%!   if isempty(line) || line(1) == '#' || strncmp(line, 'function', 8)
%!     continue
%!   end
%!   c = strsplit(line, "\t", 'CollapseDelimiters', false);
%!   v = zeros(1, 3);
%!   for j = 1:3
%!     if strcmp(c{1 + j}, '-')
%!       v(j) = 0.5;
%!     else
%!       v(j) = str2double(c{1 + j});
%!     end
%!   end
%!   if ~isempty(regexp(c{1}, '^(gamma_dist|f_quantile|binomial|neg_binomial)', 'once'))
%!     n = 3;
%!   else
%!     n = 2;
%!   end
%!   f = str2func(['ricemath.special.' c{1}]);
%!   args = num2cell(v(1:n));
%!   if ~strcmp(c{8}, '-')
%!     [y, err] = f(args{:});
%!     if ~isempty(y) || err.status == 0
%!       bad{end + 1} = c{1};
%!     end
%!     errors = errors + 1;
%!     continue
%!   end
%!   got = f(args{:});
%!   want = str2double(c{5});
%!   if want == 0
%!     e = abs(got);
%!   else
%!     e = abs((got - want) / want);
%!   end
%!   if ~(e <= str2double(c{7}))
%!     bad{end + 1} = sprintf('%s: %g != %g', c{1}, got, want);
%!   end
%!   count = count + 1;
%! end
%! assert(isempty(bad), strjoin(bad(1:min(5, numel(bad))), '; '));
%! assert(count >= 1000);
%! assert(errors >= 1);

%!test
%! % Given a degrees of freedom that is not positive, when chi2_cdf is called,
%! % then the detail names the argument.
%! [y, err] = ricemath.special.chi2_cdf(1, -1);
%! assert(isempty(y));
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'k');
