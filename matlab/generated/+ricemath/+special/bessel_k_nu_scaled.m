function [y, err] = bessel_k_nu_scaled(nu, x)
%BESSEL_K_NU_SCALED Special function bessel_k_nu_scaled (group: props points to four values: 1 if principal, 1 if even, the order, the conductor), element by element.
%   Y = ricemath.special.bessel_k_nu_scaled(nu, x) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     nu  real numeric array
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

    [y, err] = ricemath_special_call('bessel_k_nu_scaled', nargout, nu, x);
end
