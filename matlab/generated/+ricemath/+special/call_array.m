function [y, status] = call_array(name, varargin)
%CALL_ARRAY One C call for a whole array of a function of the bulk table.
%   [Y, STATUS] = ricemath.special.call_array(NAME, X1, ...) calls the C library one time
%   for all rows. A scalar input is used for every row. The other inputs have one size.
%
%   Inputs:
%     name  character vector, the name of a function of the bulk table
%     x1... real numeric arrays, one for each input of the function
%
%   Outputs:
%     y  double array of the input shape; NaN for a bad row
%     status  int32 array of the input shape; 0 for a good row, 1 invalid input,
%             2 no value, 3 no convergence
%
%   Errors:
%     ricemath:special:usage  an unknown name, a wrong column count or sizes that differ
%
% Copyright (c) 2026 Kevin J. Rice

    for k = 1:numel(varargin)
        v = varargin{k};
        if ~((isnumeric(v) || islogical(v)) && isreal(v))
            error('ricemath:special:usage', 'inputs must be real numeric arrays');
        end
        varargin{k} = full(double(v));
    end
    [y, status] = ricemath_special_mex('batch', name, varargin{:});
end
