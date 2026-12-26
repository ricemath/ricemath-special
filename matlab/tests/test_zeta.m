function test_zeta()
    % TEST_ZETA Replay the Hardy Z, zeta zero and Stieltjes reference rows.
    %   Run through run_tests or test('test_zeta').
    % Copyright (c) 2026 Kevin J. Rice
    test('test_zeta');
end

%!test
%! % Given the reference file of tests/data, when each row is called, then it is within the bound.
%! lines = strsplit(fileread(fullfile('tests', 'data', 'zeta_complex', 'zeta_complex.tsv')), "\n");
%! count = 0;
%! names = {'riemann_siegel_theta', 'hardy_z', 'gram_point', 'zeta_zero', 'stieltjes_gamma'};
%! for k = 1:numel(lines)
%!   f = strsplit(lines{k}, "\t");
%!   if isempty(lines{k}) || lines{k}(1) == '#' || numel(f) ~= 7 || ~any(strcmp(f{1}, names))
%!     continue;
%!   end
%!   want = str2double(f{6});
%!   got = ricemath.special.(f{1})(str2double(f{2}));
%!   assert(abs(got - want) <= 1e-7 * max(1, abs(want)), lines{k});
%!   count = count + 1;
%! end
%! assert(count > 50);

%!test
%! % Given an invalid input, when the function is called, then the error is raised.
%! [y, err] = ricemath.special.zeta_zero(0);
%! assert(isempty(y));
%! assert(err.kind_name, 'invalid_input');
%! [y, err] = ricemath.special.hardy_z(NaN);
%! assert(err.kind_name, 'invalid_input');
