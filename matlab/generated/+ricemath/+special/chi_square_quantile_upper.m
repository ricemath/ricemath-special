function [y, err] = chi_square_quantile_upper(q, k)
%CHI_SQUARE_QUANTILE_UPPER Special function chi_square_quantile_upper (group: distribution functions), element by element.
%   Y = ricemath.special.chi_square_quantile_upper(q, k) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     q  real numeric array
%     k  real numeric array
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

    [y, err] = ricemath_special_call('chi_square_quantile_upper', nargout, q, k);
end
