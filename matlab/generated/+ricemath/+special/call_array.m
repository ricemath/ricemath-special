function [y, status, stats] = call_array(name, varargin)
%CALL_ARRAY One C call for a whole array of a function of the bulk table.
%   [Y, STATUS] = ricemath.special.call_array(NAME, X1, ...) calls the C library one time
%   for all rows. A scalar input is used for every row. The other inputs have one size.
%   [Y, STATUS, STATS] = ricemath.special.call_array(NAME, X1, ..., 'Statistics', S)
%   also counts the results in the C library. S comes from ricemath.special.bulk_stats
%   or is the STATS of an earlier call. Without the Statistics option the call works
%   as before.
%
%   Inputs:
%     name  character vector, the name of a function of the bulk table
%     x1... real numeric arrays, one for each input of the function
%     Statistics  struct from bulk_stats (name-value argument, optional)
%     FirstRow  number of the first row in the whole file, default 0 (optional)
%     Values  false leaves y empty when only the statistics are wanted (optional)
%
%   Outputs:
%     y  double array of the input shape; NaN for a bad row
%     status  int32 array of the input shape; 0 for a good row, 1 invalid input,
%             2 no value, 3 no convergence
%     stats  struct with the fields summary, limits, histogram and groups
%
%   Errors:
%     ricemath:special:usage  an unknown name, a wrong column count, sizes that differ
%                             or a bad option
%
% Copyright (c) 2026 Kevin J. Rice

    first = find(cellfun(@ischar, varargin), 1);
    options = {};
    if ~isempty(first)
        options = varargin(first:end);
        varargin = varargin(1:first - 1);
    end
    for k = 1:numel(varargin)
        v = varargin{k};
        if ~((isnumeric(v) || islogical(v)) && isreal(v))
            error('ricemath:special:usage', 'inputs must be real numeric arrays');
        end
        varargin{k} = full(double(v));
    end
    if isempty(options)
        [y, status] = ricemath_special_mex('batch', name, varargin{:});
        return;
    end
    opt = read_options(options);
    [y, status, stats] = ricemath_special_mex('stats_batch', name, opt.FirstRow, ...
                                              opt.Values, opt.Statistics, varargin{:});
end

function opt = read_options(options)
    opt = struct('Statistics', [], 'FirstRow', 0, 'Values', true);
    if mod(numel(options), 2) ~= 0
        error('ricemath:special:usage', 'options are name-value pairs');
    end
    for k = 1:2:numel(options)
        if ~ischar(options{k}) || ~isfield(opt, options{k})
            error('ricemath:special:usage', 'unknown option');
        end
        opt.(options{k}) = options{k + 1};
    end
    if ~isstruct(opt.Statistics)
        error('ricemath:special:usage', ...
              'the Statistics option needs a struct from bulk_stats');
    end
end
