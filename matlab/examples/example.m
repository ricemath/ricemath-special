% Typical calls through the ricemath.special C library bindings.
% Copyright (c) 2026 Kevin J. Rice
fprintf('gamma(4.5) = %.12g\n', ricemath.special.gamma(4.5));
fprintf('erf(0.5) = %.12g\n', ricemath.special.erf(0.5));
fprintf('gamma_p(2.5, 1.5) = %.12g\n', ricemath.special.gamma_p(2.5, 1.5));
fprintf('beta_inc(2.5, 3.5, 0.4) = %.12g\n', ricemath.special.beta_inc(2.5, 3.5, 0.4));
fprintf('gamma(single(4.5)) = %.12g\n', ricemath.special.gamma(single(4.5)));
[y, err] = ricemath.special.gamma(NaN);
fprintf('gamma(NaN): empty = %d, status = %d, field = %s\n', ...
        isempty(y), err.status, err.field);
