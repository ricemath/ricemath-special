function test_trig_ei()
    % TEST_TRIG_EI Replay the Fresnel, trig integral and Ei reference files.
    %   Run through run_tests or test('test_trig_ei').
    % Copyright (c) 2026 Kevin J. Rice
    test('test_trig_ei');
end

%!test
%! % Given the reference files of tests/data, when each row is called, then it is within the bound.
%! data = fullfile('tests', 'data');
%! lines = strsplit(fileread(fullfile(data, 'fresnel_trig', 'fresnel_trig.tsv')), "\n");
%! count = 0;
%! for k = 1:numel(lines)
%!   f = strsplit(lines{k}, "\t");
%!   if isempty(lines{k}) || lines{k}(1) == '#' || numel(f) ~= 4 || any(f{3} == ',')
%!     continue;
%!   end
%!   want = str2double(f{3});
%!   got = ricemath.special.(f{1})(str2double(f{2}));
%!   slack = 2e-16 * strcmp(f{4}, 'z') + 1e-300 * (abs(want) < 2.3e-308);
%!   assert(abs(got - want) <= 1e-15 * abs(want) + slack, lines{k});
%!   count = count + 1;
%! end
%! assert(count > 2900);
%! lines = strsplit(fileread(fullfile(data, 'ei', 'ei.tsv')), "\n");
%! count = 0;
%! for k = 1:numel(lines)
%!   f = strsplit(lines{k}, "\t");
%!   if isempty(lines{k}) || lines{k}(1) == '#' || numel(f) ~= 7 || ~strcmp(f{3}, '-') ...
%!       || strcmp(f{1}, 'function')
%!     continue;
%!   end
%!   got = ricemath.special.(f{1})(str2double(f{2}));
%!   assert(abs(got - str2double(f{4})) / str2double(f{6}) <= str2double(f{7}) * eps, lines{k});
%!   count = count + 1;
%! end
%! assert(count > 1000);

%!test
%! % Given an invalid input, when the function is called, then the error is raised.
%! [y, err] = ricemath.special.fresnel_c(NaN);
%! assert(isempty(y));
%! assert(err.kind_name, 'invalid_input');
%! [y, err] = ricemath.special.cos_integral(-1);
%! assert(err.kind_name, 'invalid_input');
%! assert(ricemath.special.expint_ei(single(1)), single(1.8951178), 1e-6);
