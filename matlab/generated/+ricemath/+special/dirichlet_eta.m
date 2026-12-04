function [y, err] = dirichlet_eta(s)
%DIRICHLET_ETA Special function dirichlet_eta (group: inverse incomplete beta), element by element.
%   Y = ricemath.special.dirichlet_eta(s) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     s  real numeric array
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

    [y, err] = ricemath_special_call('dirichlet_eta', nargout, s);
end
