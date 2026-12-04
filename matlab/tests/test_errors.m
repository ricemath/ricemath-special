function test_errors()
    % TEST_ERRORS Check both public error forms and C detail fields.
    %   Run through run_tests or test('test_errors').
    % Copyright (c) 2026 Kevin J. Rice
    test('test_errors');
end

%!test
%! % Given invalid input, when two outputs are requested, then C detail is returned.
%! [y, err] = ricemath.special.gamma(NaN);
%! assert(isempty(y));
%! assert(err.status, 257);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'x');
%! assert(err.reason, 'must be finite');
%! assert(err.message, 'invalid input x: must be finite');
%! assert(sort(fieldnames(err)), sort({'status'; 'kind_name'; 'field'; 'reason'; 'message'}));
%! try
%!   ricemath.special.gamma(NaN);
%!   assert(false);
%! catch thrown
%!   assert(thrown.identifier, 'ricemath:special:invalid_input');
%!   assert(thrown.message, err.message);
%! end

%!test
%! % Given a pole, when either form is used, then the no-value detail is preserved.
%! [y, err] = ricemath.special.gamma(0);
%! assert(isempty(y));
%! assert(err.status, 2);
%! assert(err.kind_name, 'no_value');
%! assert(err.field, '');
%! assert(err.message, ['no value: ' err.reason]);
%! try
%!   ricemath.special.gamma(0);
%!   assert(false);
%! catch thrown
%!   assert(thrown.identifier, 'ricemath:special:no_value');
%!   assert(thrown.message, err.message);
%! end

%!test
%! [y, err] = ricemath.special.gamma(single([1 2]));
%! assert(y, single([1 1]));
%! assert(isempty(err));
%! [y, err] = ricemath.special.gamma([1 NaN 2]);
%! assert(isempty(y));
%! assert(err.status, 257);
%! [y, err] = ricemath.special.beta(1, -1);
%! assert(isempty(y));
%! assert(err.status, 513);
%! assert(err.field, 'b');

%!test
%! % Given fixture error kinds, when both forms run, then status and text agree.
%! cases = {@() ricemath.special.gamma(NaN), ...
%!          @() ricemath.special.gamma(0), ...
%!          @() ricemath.special.gamma_p(1e6, 1e6)};
%! kinds = {'invalid_input', 'no_value', 'no_convergence'};
%! for k = 1:numel(cases)
%!   [y, err] = cases{k}();
%!   assert(isempty(y));
%!   assert(err.kind_name, kinds{k});
%!   assert(mod(err.status, 256), k);
%!   assert(ischar(err.field));
%!   assert(ischar(err.reason));
%!   try
%!     cases{k}();
%!     assert(false);
%!   catch thrown
%!     assert(thrown.identifier, ['ricemath:special:' kinds{k}]);
%!     assert(thrown.message, err.message);
%!   end
%! end
