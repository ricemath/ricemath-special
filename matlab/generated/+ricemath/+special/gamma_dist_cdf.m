function [y, err] = gamma_dist_cdf(x, shape, scale)
%GAMMA_DIST_CDF Special function gamma_dist_cdf (group: distribution functions), element by element.
%   Y = ricemath.special.gamma_dist_cdf(x, shape, scale) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     x  real numeric array
%     shape  real numeric array
%     scale  real numeric array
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

    [y, err] = ricemath_special_call('gamma_dist_cdf', nargout, x, shape, scale);
end
