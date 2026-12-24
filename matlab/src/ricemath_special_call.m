function [y, err] = ricemath_special_call(name, outputs, varargin)
    % RICEMATH_SPECIAL_CALL Call one function of the ricemath special MEX gateway.
    %   Y = ricemath_special_call(NAME, OUTPUTS, X1, ...) checks inputs, calls the gateway and
    %   gives Y in the shape of the inputs; Y is single when any input is single.
    %
    %   Inputs:
    %     outputs  number of outputs requested by the public caller
    %     name  character vector, the function name in the gateway table
    %     x1... real numeric or logical arrays (dimensionless); scalars broadcast
    %
    %   Outputs:
    %     y  double or single array, empty on a C error
    %     err  empty on success, otherwise the C status and detail; returned when OUTPUTS is 2
    %
    %   Errors:
    %     ricemath:special:usage  an input is not real numeric, or the sizes differ
    %     ricemath:special:<kind name>  a status of the C library
    %
    % Copyright (c) 2026 Kevin J. Rice

    use_single = false;
    for k = 1:numel(varargin)
        v = varargin{k};
        if ~((isnumeric(v) || islogical(v)) && isreal(v))
            if isstruct(v)
                [y, err] = measured_call(name, use_single, varargin, k);
                return
            end
            error('ricemath:special:usage', 'inputs must be real numeric arrays');
        end
        use_single = use_single || isa(v, 'single');
        varargin{k} = full(double(v));
    end
    [y, err] = ricemath_special_mex(name, double(use_single), varargin{:});
    if ~isempty(err)
        switch err.kind_name
            case 'invalid_input'
                err.message = ['invalid input ' err.field ': ' err.reason];
            case 'no_value'
                err.message = ['no value: ' err.reason];
            case 'no_convergence'
                err.message = ['no convergence: ' err.reason];
            otherwise
                err.message = err.reason;
        end
        if outputs < 2
            error(['ricemath:special:' err.kind_name], '%s', err.message);
        end
        return
    end
    if use_single
        y = single(y);
    end
end

function [y, err] = measured_call(name, use_single, args, first)
    % MEASURED_CALL Call the measured form: scalar structs with value and std_dev.
    %   Reached only after the numeric path found a struct; plain numbers are exact.
    %   Y is a struct with value, std_dev, gradient (one slope per input) and unavailable.
    count = numel(args);
    values = zeros(1, count);
    spread = zeros(1, count);
    for k = 1:count
        v = args{k};
        if k < first || ((isnumeric(v) || islogical(v)) && isreal(v))
            values(k) = double(v);
            use_single = use_single || isa(v, 'single');
        else
            [values(k), spread(k), is_single] = measured_input(v);
            use_single = use_single || is_single;
        end
    end
    [r, err] = ricemath_special_mex('uncertain', name, double(use_single), values, spread);
    y = [];
    if ~isempty(err)
        kind_name = err.kind_name;
        switch mod(err.status, 256)
            case 7
                kind_name = 'invalid_correlation';
            case 8
                kind_name = 'unavailable';
        end
        error(['ricemath:special:' kind_name], '%s', [kind_name ': ' err.reason]);
    end
    names = regexp(r.names, '[^,]+', 'match');
    kind = mod(r.note, 256);
    if kind == 1
        position = floor(r.note / 256);
        label = '';
        if position >= 1 && position <= numel(names)
            label = names{position};
        end
        warning('ricemath:special:near_limit', 'near_limit: %s (%s)', label, name);
    end
    y = struct('value', r.value, 'std_dev', r.std_dev, 'gradient', r.gradient, ...
               'unavailable', struct());
    if use_single
        y.value = single(y.value);
        y.std_dev = single(y.std_dev);
        y.gradient = single(y.gradient);
    end
end

function [value, deviation, is_single] = measured_input(v)
    % MEASURED_INPUT Read one scalar struct with the fields value and std_dev.
    if ~isscalar(v)
        error('ricemath:special:usage', 'struct arrays are not accepted; pass one scalar struct');
    end
    if ~isfield(v, 'value') || ~isfield(v, 'std_dev')
        error('ricemath:special:usage', 'a measured input needs the fields value and std_dev');
    end
    value = v.value;
    deviation = v.std_dev;
    ok = isnumeric(value) && isreal(value) && isscalar(value) && ...
         isnumeric(deviation) && isreal(deviation) && isscalar(deviation);
    if ~ok
        error('ricemath:special:usage', 'value and std_dev must be real numeric scalars');
    end
    is_single = isa(value, 'single') || isa(deviation, 'single');
    value = double(value);
    deviation = double(deviation);
    if ~(deviation >= 0 && deviation < Inf)
        error('ricemath:special:invalid_input', ...
              'invalid input std_dev: must be finite and at least 0');
    end
end
