function test_special()
    % TEST_SPECIAL Replay the special-function reference files with the bound of the Rust tests.
    % Copyright (c) 2026 Kevin J. Rice
    root = fullfile(fileparts(mfilename('fullpath')), '..', '..', 'tests', 'data');
    failures = {};
    total = 0;
    files = {'bessel/bessel.tsv', 'bessel/bessel_f32.tsv', 'airy/airy.tsv', 'airy/airy_f32.tsv', ...
             'lambert_w/lambert_w.tsv', 'lambert_w/lambert_w_f32.tsv', ...
             'faddeeva/faddeeva.tsv', 'faddeeva/faddeeva_f32.tsv'};
    for k = 1:numel(files)
        narrow = ~isempty(strfind(files{k}, '_f32'));
        airy = strncmp(files{k}, 'airy', 4) || strncmp(files{k}, 'lambert_w', 9);
        voigt = strncmp(files{k}, 'faddeeva', 8);
        [n, bad] = replay_file(fullfile(root, files{k}), narrow, airy, voigt);

        total = total + n;
        failures = [failures bad];
    end
    [n, bad] = replay_stable(fullfile(root, 'stable.dat'), false);
    total = total + n;
    failures = [failures bad];
    [n, bad] = replay_stable(fullfile(root, 'stable_f32.dat'), true);
    total = total + n;
    failures = [failures bad];
    [n, bad] = replay_polylog(fullfile(root, 'polylog', 'polylog.tsv'));
    total = total + n;
    failures = [failures bad];
    [n, bad] = replay_hyp1f1(fullfile(root, 'hyp1f1', 'hyp1f1.tsv'));
    total = total + n;
    failures = [failures bad];
    fprintf('MATLAB special replay: %d rows, %d differences\n', total, numel(failures));
    for k = 1:min(10, numel(failures))
        fprintf('%s\n', failures{k});
    end
    assert(total > 0, 'no reference rows');
    assert(isempty(failures), 'Bessel, Airy, Lambert W and Voigt replay differences');
end

function [count, failures] = replay_polylog(path)
    % Check each row of polylog.tsv like tests/polylog.rs: relative bound, or the named error.
    lines = strsplit(strtrim(fileread(path)), '\n');
    count = 0;
    failures = {};
    for k = 1:numel(lines)
        line = lines{k};
        if isempty(line) || line(1) == '#' || strncmp(line, 'function', 8)
            continue
        end
        cells = strsplit(line, '\t');
        name = cells{1};
        s = str2double(cells{2});
        x = str2double(cells{3});
        f = str2func(['ricemath.special.' name]);
        one_arg = {'fermi_dirac_minus_half', 'fermi_dirac_half', 'fermi_dirac_three_halves'};
        if any(strcmp(name, one_arg))
            [y, err] = f(x);
        else
            [y, err] = f(s, x);
        end
        count = count + 1;
        failures = [failures polylog_row(k, name, cells, y, err)];
    end
end

function bad = polylog_row(k, name, cells, y, err)
    % Return {} when the row agrees, else one message.
    kind = cells{4};
    want = str2double(cells{5});
    if ~isempty(err)
        if strcmp(kind, 'NoValue') || strcmp(kind, 'NS-OK')
            ok = strcmp(err.kind_name, 'no_value');
        else
            ok = strcmp(err.kind_name, 'invalid_input') && ...
                 strcmp(kind, ['InvalidInput:' err.field]);
        end
    elseif any(strcmp(kind, {'-', 'NS-OK'}))
        if want == 0
            rel = abs(y);
        else
            rel = abs(y - want) / abs(want);
        end
        ok = rel <= str2double(cells{6});
    else
        ok = false;
    end
    bad = {};
    if ~ok
        bad = {sprintf('line %d %s: replay', k, name)};
    end
end

function [count, failures] = replay_hyp1f1(path)
    % Check the M points of hyp1f1.tsv with the relative bound 1e-13; skip points near a zero.
    lines = strsplit(strtrim(fileread(path)), '\n');
    count = 0;
    failures = {};
    for k = 1:numel(lines)
        line = lines{k};
        if isempty(line) || line(1) == '#' || ~strncmp(line, sprintf('hyp1f1\t'), 7)
            continue
        end
        cells = strsplit(line, '\t');
        pts = strsplit(cells{2}, ';');
        for j = 1:numel(pts)
            f = str2double(strsplit(pts{j}, ','));
            if numel(f) < 5 || f(5) ~= 0
                continue
            end
            [y, err] = ricemath.special.hyp1f1(f(1), f(2), f(3));
            count = count + 1;
            if isempty(err) && abs(y - f(4)) > 1e-13 * abs(f(4))
                failures{end + 1} = sprintf('line %d hyp1f1 point %d: replay', k, j);
            end
        end
    end
    [~, err] = ricemath.special.hyp1f1(1, 2, 1000);
    count = count + 1;
    if isempty(err) || ~strcmp(err.kind_name, 'invalid_input')
        failures{end + 1} = 'hyp1f1: invalid input not reported';
    end
end

function [count, failures] = replay_stable(path, narrow)
    % Check every row of a stable helper reference file with the bound of tests/stable.rs.
    lines = strsplit(strtrim(fileread(path)), '\n');
    count = 0;
    failures = {};
    if narrow
        eps_ = 2^-23;
        tiny = 2^-126;
    else
        eps_ = 2^-52;
        tiny = 2^-1022;
    end
    for k = 1:numel(lines)
        line = lines{k};
        if isempty(line) || line(1) == '#' || strncmp(line, 'function', 8)
            continue
        end
        cells = strsplit(line, '\t');
        name = cells{1};
        args = num2cell(cellfun(@str2double, strsplit(cells{2}, ',')));
        if narrow
            args = cellfun(@single, args, 'UniformOutput', false);
        end
        if strcmp(name, 'logsumexp')
            args = {[args{:}]};
        end
        count = count + 1;
        f = str2func(['ricemath.special.' name]);
        [y, err] = f(args{:});
        ok = stable_row_ok(name, cells{3}, y, err, args, eps_, tiny);
        if ~ok
            failures{end + 1} = sprintf('line %d %s: stable replay', k, name);
        end
    end
end

function [count, failures] = replay_file(path, narrow, airy, voigt)
    % Check every row of one reference file that a wrapper can answer.
    lines = strsplit(strtrim(fileread(path)), '\n');
    count = 0;
    failures = {};
    for k = 1:numel(lines)
        line = lines{k};
        if isempty(line) || line(1) == '#' || strncmp(line, 'function', 8)
            continue
        end
        cells = strsplit(line, '\t');
        name = cells{1};
        skip = '(_u|_complex)$';
        if strcmp(name, 'faddeeva_w') || ~isempty(regexp(name, skip, 'once'))
            continue
        end
        count = count + 1;
        try
            check_row(cells, name, narrow, airy, voigt);
        catch err
            failures{end + 1} = sprintf('line %d %s: %s', k, name, err.message);
        end
    end
end

function [args, pick] = vector_args(name, cells, args)
    % Arguments of a fill or zeros call and the index of the value to compare (0: none).
    pick = 0;
    if ~isempty(regexp(name, '_fill$', 'once'))
        pick = str2double(cells{2}) + 1;
        args = {args{1}, pick};
    elseif ~isempty(regexp(name, '_zeros$', 'once'))
        pick = double(args{1});
    end
end

function check_row(cells, name, narrow, airy, voigt)
    % Compare one row: value within k * eps * scale, or the named error.
    if voigt
        col = struct('x', 2, 'error', 5, 'o', 6, 'peer', 7, 'scale', 8, 'k', 9);
        args = {str2double(cells{2}), str2double(cells{3}), str2double(cells{4})};
    elseif airy
        col = struct('x', 2, 'error', 3, 'o', 4, 'peer', 5, 'scale', 6, 'k', 7);
        args = {str2double(cells{col.x})};
    else
        col = struct('x', 3, 'error', 4, 'o', 5, 'peer', 6, 'scale', 7, 'k', 8);
        args = {str2double(cells{col.x})};
        if any(strcmp(name, {'bessel_jn', 'bessel_yn', 'bessel_in', 'bessel_ine', ...
                             'bessel_kn', 'bessel_kne', 'spherical_bessel_j', ...
                             'spherical_bessel_y'}))
            args = {str2double(cells{2}), args{1}};
        end
    end
    if narrow
        args(end) = {single(args{end})};
        eps_ = 2^-23;
    else
        eps_ = 2^-52;
    end
    f = str2func(['ricemath.special.' name]);
    [args, pick] = vector_args(name, cells, args);
    [y, err] = f(args{:});
    if pick > 0 && isempty(err)
        y = y(pick);
    end
    kind = cells{col.error};
    if strcmp(kind, '-')
        assert(isempty(err), 'unexpected error');
        bound = str2double(cells{col.k}) * eps_ * str2double(cells{col.scale});
        assert(abs(double(y) - str2double(cells{col.o})) <= bound, 'outside bound');
    elseif strcmp(kind, 'NoValue')
        assert(~isempty(err) && strcmp(err.kind_name, 'no_value'), 'no_value expected');
    else
        assert(~isempty(err) && strcmp(err.kind_name, 'invalid_input'), 'invalid_input expected');
        field = regexprep(kind, '^[A-Za-z]*:?', '');
        assert(voigt || isempty(field) || strcmp(err.field, field), 'error field differs');
    end
end

%!test
%! % Given the Bessel and Airy reference files, when replayed, then every row is in its bound.
%! test_special();

function ok = stable_row_ok(name, expected, y, err, args, eps_rel, tiny)
    % Compare one result with its reference text.
    if strcmp(expected, 'ERR')
        ok = ~isempty(err) && strcmp(err.kind_name, 'invalid_input');
        return
    end
    want = str2double(expected);
    got = double(y);
    scale = 0;
    if any(strcmp(name, {'logaddexp', 'logsubexp', 'logsumexp'}))
        scale = max(abs(double([args{:}])));
    end
    if isnan(want)
        ok = isnan(got);
    elseif ~isfinite(want) || isinf(got)
        ok = isequal(got, want);
    else
        bound = 2 * eps_rel * abs(want) + tiny * eps_rel + eps_rel * scale;
        ok = isempty(err) && abs(got - want) <= bound;
    end
end
