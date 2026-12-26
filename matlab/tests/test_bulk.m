function test_bulk()
    % TEST_BULK Check the bulk call ricemath.special.call_array.
    %   Run through run_tests or test('test_bulk').
    % Copyright (c) 2026 Kevin J. Rice
    test('test_bulk');
end

%!test
%! % Given one bad row, when the bulk call runs, then good rows equal the plain call
%! % and the status array marks the bad row.
%! x = [1 2.5 NaN 4 0];
%! [y, status] = ricemath.special.call_array('ln_gamma', x);
%! assert(size(y), size(x));
%! assert(class(status), 'int32');
%! assert(status, int32([0 0 1 0 2]));
%! assert(isnan(y(3)) && isnan(y(5)));
%! for k = [1 2 4]
%!   assert(y(k), ricemath.special.ln_gamma(x(k)));
%! end

%!test
%! % Given a constant input, when the bulk call runs, then the scalar is used for every row.
%! x = [0.5; 1; 2; 4];
%! [y, status] = ricemath.special.call_array('gamma_p', 2.5, x);
%! assert(size(y), [4 1]);
%! assert(status, zeros(4, 1, 'int32'));
%! for k = 1:4
%!   assert(y(k), ricemath.special.gamma_p(2.5, x(k)));
%! end

%!test
%! % Given a wrong call, when the bulk call runs, then a usage error is raised.
%! assert_error = @(varargin) ricemath.special.call_array(varargin{:});
%! try
%!   assert_error('no_such_function', 1);
%!   assert(false);
%! catch thrown
%!   assert(thrown.identifier, 'ricemath:special:usage');
%! end
%! try
%!   assert_error('gamma_p', [1 2], [1 2 3]);
%!   assert(false);
%! catch thrown
%!   assert(thrown.identifier, 'ricemath:special:usage');
%! end
