function [y, err] = gamma_q_inv(a, q)
%GAMMA_Q_INV Special function gamma_q_inv (group: inverse incomplete gamma), element by element.
%   Y = ricemath.special.gamma_q_inv(a, q) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     a  real numeric array
%     q  real numeric array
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

    [y, err] = ricemath_special_call('gamma_q_inv', nargout, a, q);
end
