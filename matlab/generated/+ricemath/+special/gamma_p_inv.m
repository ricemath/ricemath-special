function [y, err] = gamma_p_inv(a, p)
%GAMMA_P_INV Special function gamma_p_inv (group: inverse incomplete gamma), element by element.
%   Y = ricemath.special.gamma_p_inv(a, p) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     a  real numeric array
%     p  real numeric array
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

    [y, err] = ricemath_special_call('gamma_p_inv', nargout, a, p);
end
