function [y, err] = spherical_bessel_y(n, x)
%SPHERICAL_BESSEL_Y Special function spherical_bessel_y (group: inverse incomplete beta), element by element.
%   Y = ricemath.special.spherical_bessel_y(n, x) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     n  real numeric array; integer-valued, 0 to 4294967295
%     x  real numeric array
%
%   Outputs:
%     y  array of the input shape; double, or single when any input is single.
%     err  empty on success; C status and detail on failure (y is empty).
%
%   Errors:
%     ricemath:special:<kind name>  with the error detail text of the C library
%     (invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error).
%
% Copyright (c) 2026 Kevin J. Rice

    [y, err] = ricemath_special_call('spherical_bessel_y', nargout, n, x);
end
