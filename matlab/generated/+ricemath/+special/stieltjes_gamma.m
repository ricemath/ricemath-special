function [y, err] = stieltjes_gamma(k)
%STIELTJES_GAMMA Special function stieltjes_gamma (group: ), element by element.
%   Y = ricemath.special.stieltjes_gamma(k) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     k  real numeric array; integer-valued, 0 to 4294967295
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

    [y, err] = ricemath_special_call('stieltjes_gamma', nargout, k);
end
