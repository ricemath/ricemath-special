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

%!test
%! % Given the rows of BULK-4, when statistics are asked for, then the fields equal a
%! % second pass over the plain results.
%! n = 500;
%! x = (1:n) * 0.004 - 2;
%! x(mod(0:n - 1, 7) == 3) = NaN;
%! [yp, sp] = ricemath.special.call_array('erf', x);
%! good = yp(sp == 0);
%! s = ricemath.special.bulk_stats('Limits', [0 0.5], 'Histogram', [-1 1 8]);
%! [y, status, st] = ricemath.special.call_array('erf', x, 'Statistics', s);
%! assert(isequaln(y, yp));
%! assert(status, sp);
%! sm = st.summary;
%! assert(sm.count, numel(good));
%! assert(sm.failed, sum(sp ~= 0));
%! assert(sm.mean, mean(good), 1e-13);
%! assert(sm.std_dev, std(good), 1e-12);
%! assert(sm.min, min(good));
%! assert(sm.max, max(good));
%! assert(yp(sm.min_row + 1), sm.min);
%! assert(st.limits(:, 2)', [sum(good < 0) sum(good < 0.5)]);
%! assert(st.limits(:, 3)', [sum(good >= 0) sum(good >= 0.5)]);
%! assert(sum(st.histogram.counts) + st.histogram.below + st.histogram.above, numel(good));
%! assert(st.histogram.below, sum(good < -1));

%!test
%! % Given no Statistics option, when the bulk call runs, then it works as before.
%! [y, status] = ricemath.special.call_array('erf', [0 1]);
%! assert(status, int32([0 0]));
%! assert(y(2), ricemath.special.erf(1));

%!test
%! % Given two chunks, when their statistics are merged, then the result equals the
%! % statistics of the joined data.
%! n = 300;
%! x = (1:n) * 0.004 - 2;
%! x(mod(0:n - 1, 7) == 3) = NaN;
%! mk = @() ricemath.special.bulk_stats('Limits', 0.25, 'Histogram', [-1 1 5]);
%! [~, ~, whole] = ricemath.special.call_array('erf', x, 'Statistics', mk(), 'Values', false);
%! [~, ~, a] = ricemath.special.call_array('erf', x(1:120), 'Statistics', mk());
%! [~, ~, b] = ricemath.special.call_array('erf', x(121:300), 'Statistics', mk(), 'FirstRow', 120);
%! j = ricemath.special.bulk_stats_merge(a, b);
%! assert(j.summary.count, whole.summary.count);
%! assert(j.summary.failed, whole.summary.failed);
%! assert(j.summary.mean, whole.summary.mean, 1e-13);
%! assert(j.summary.min_row, whole.summary.min_row);
%! assert(j.limits, whole.limits);
%! assert(j.histogram.counts, whole.histogram.counts);
%! [~, ~, c] = ricemath.special.call_array('erf', x(121:300), 'Statistics', a, 'FirstRow', 120);
%! assert(c.histogram.counts, whole.histogram.counts);
%! try
%!   ricemath.special.bulk_stats_merge(a, ricemath.special.bulk_stats('Summary', false));
%!   assert(false);
%! catch thrown
%!   assert(thrown.identifier, 'ricemath:special:usage');
%! end

%!test
%! % Given group numbers, when statistics are asked for, then each group has a summary.
%! x = [0.1 0.2 0.3 0.4 0.5 0.6];
%! s = ricemath.special.bulk_stats('Summary', false, 'Groups', [0 1 0 1 0 1]);
%! [~, ~, st] = ricemath.special.call_array('erf', x, 'Statistics', s);
%! assert(numel(st.groups), 2);
%! assert(st.groups(1).count, 3);
%! ref = arrayfun(@(v) ricemath.special.erf(v), x([1 3 5]));
%! assert(st.groups(1).mean, mean(ref), 1e-14);
%! try
%!   ricemath.special.bulk_stats('Histogram', [1 0 4]);
%!   assert(false);
%! catch thrown
%!   assert(thrown.identifier, 'ricemath:special:usage');
%! end
