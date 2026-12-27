function test_bessel_real()
    % TEST_BESSEL_REAL Replay real-order scalar functions through the C boundary.
    % Copyright (c) 2026 Kevin J. Rice
    test('test_bessel_real');
end

%!test
%! % Given common reference rows, when both precisions run, then Rust tolerances hold.
%! names = {'bessel_j_nu', 'bessel_y_nu', 'bessel_i_nu', 'bessel_k_nu', ...
%!          'bessel_i_nu_scaled', 'bessel_k_nu_scaled'};
%! files = {'jy.tsv', 'ik.tsv'};
%! for table = 1:2
%!   offset = 2 * (table - 1);
%!   lines = strsplit(fileread(fullfile('tests', 'data', 'bessel_real', files{table})), "\n");
%!   checked = 0;
%!   for row = 1:numel(lines)
%!     if ~strncmp(lines{row}, 'bessel_', 7)
%!       continue
%!     end
%!     c = strsplit(lines{row}, "\t");
%!     nu = str2double(c{2});
%!     x = str2double(c{3});
%!     whole = abs(nu - round(nu)) < 1e-12;
%!     transition = abs(nu) >= 1 && x >= 0.5 * abs(nu) && x <= 2 * abs(nu);
%!     if table == 1 && whole
%!       relative = 1e-14;
%!     elseif transition
%!       relative = 1e-13;
%!     elseif table == 1
%!       relative = 2.2e-15;
%!     else
%!       relative = 5e-15;
%!     end
%!     for column = 4:numel(c)
%!       if strcmp(c{column}, '-')
%!         continue
%!       end
%!       want = str2double(c{column});
%!       f = str2func(['ricemath.special.' names{offset + column - 3}]);
%!       [got, err] = f(nu, x);
%!       if ~isempty(err)
%!         assert(table, 1);
%!         assert(err.kind_name, 'no_value');
%!         assert(~isempty(strfind(err.reason, 'not supported')));
%!         assert(~whole && ~(abs(nu - round(nu)) >= 0.25 && x <= 1.5 * sqrt(abs(nu) + 1)));
%!         continue
%!       end
%!       assert(abs(got - want) <= relative * abs(want) || ...
%!              (table == 1 && abs(got - want) <= 1e-15));
%!       if double(single(nu)) == nu && double(single(x)) == x && ...
%!          abs(want) >= 1e-30 && abs(want) <= 1e37
%!         actual = double(f(single(nu), single(x)));
%!         assert(abs(actual - want) <= 1e-6 * abs(want) || ...
%!                (table == 1 && abs(actual - want) <= 1e-6));
%!       end
%!       checked = checked + 1;
%!     end
%!   end
%!   assert(checked > 800);
%! end
%! % Given an invalid order, when each function runs, then its usual error has a message.
%! for i = 1:numel(names)
%!   f = str2func(['ricemath.special.' names{i}]);
%!   [y, err] = f(201, 1);
%!   assert(isempty(y));
%!   assert(err.kind_name, 'invalid_input');
%!   assert(~isempty(err.reason));
%!   [y, err] = f(single(201), single(1));
%!   assert(isempty(y));
%!   assert(err.kind_name, 'invalid_input');
%! end
%! assert(ricemath.special.bessel_j_nu(0, 0), 1);
