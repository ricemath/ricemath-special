function [y, err] = riemann_siegel_theta(t)
%RIEMANN_SIEGEL_THETA Special function riemann_siegel_theta (group: ), element by element.
%   Y = ricemath.special.riemann_siegel_theta(t) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     t  real numeric array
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

    [y, err] = ricemath_special_call('riemann_siegel_theta', nargout, t);
end
