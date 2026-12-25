function [y, err] = bessel_ke_fill(x, len)
%BESSEL_KE_FILL Special function bessel_ke_fill: Bessel exponentially scaled K of the orders 0 to len - 1.
%   Y = ricemath.special.bessel_ke_fill(x, len) calls the ricemath special C library.
%
%   Inputs (real numeric, dimensionless):
%     x  real numeric scalar
%     len  integer scalar, 0 to 16777216; the number of values
%
%   Outputs:
%     y  row vector of len values; double, or single when any input is single.
%     err  empty on success; C status and detail on failure (y is empty).
%
%   Errors:
%     ricemath:special:<kind name>  with the error detail text of the C library
%     (invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error).
%
% Copyright (c) 2026 Kevin J. Rice

    [y, ~, err] = ricemath_special_vector_call('bessel_ke_fill', nargout >= 2, x, len);
end
