function [y, err] = voigt_profile_dsigma(x, sigma, gamma)
%VOIGT_PROFILE_DSIGMA Special function voigt_profile_dsigma (group: out points to two values: the real and the imaginary part), element by element.
%   Y = ricemath.special.voigt_profile_dsigma(x, sigma, gamma) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     x  real numeric array
%     sigma  real numeric array
%     gamma  real numeric array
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

    [y, err] = ricemath_special_call('voigt_profile_dsigma', nargout, x, sigma, gamma);
end
