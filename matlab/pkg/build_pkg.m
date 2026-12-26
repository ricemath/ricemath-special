function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a binary Octave package outside the repository.
    %   MEX_FILE must be built for the receiving Octave and platform.
    % Copyright (c) 2026 Kevin J. Rice
    root = canonicalize_file_name(fullfile(fileparts(mfilename('fullpath')), '..', '..'));
    out_dir = make_absolute_filename(out_dir);
    check_destination(out_dir, root);
    assert(exist(mex_file, 'file') == 3 || exist(mex_file, 'file') == 2, 'missing MEX file');
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    cargo = fileread(fullfile(root, 'Cargo.toml'));
    native_version = regexp(cargo, 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
    assert(version{1}, native_version{1});
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, names] = system(['python3 -I ' shell_quote(generator) ' --list']);
    assert(status, 0);
    mkdir(out_dir);
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    name = ['ricemath-special-' version{1}];
    package = fullfile(stage, name);
    inst = fullfile(package, 'inst');
    mkdir(package);
    copyfile(fullfile(root, 'matlab', 'src'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_special_mex.' mexext()]));
    write_mex_help(inst);
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    index = fopen(fullfile(package, 'INDEX'), 'w');
    assert(index >= 0, 'cannot write INDEX');
    close_index = onCleanup(@() fclose(index));
    fprintf(index, 'ricemath-special >> Real special functions\nSpecial functions\n');
    names = strsplit(strtrim(names), '\n');
    for k = 1:numel(names)
        fprintf(index, ' ricemath.special.%s\n', names{k});
    end
    fprintf(index, ' ricemath.special.version\n');
    clear close_index;
    archive = fullfile(out_dir, [name '.tar.gz']);
    command = ['tar -czf ' shell_quote(archive) ' -C ' shell_quote(stage) ' ' shell_quote(name)];
    [status, output] = system(command);
    assert(status == 0, output);
end

function write_mex_help(inst)
    % Octave looks for help text when it installs a package. A MEX file has none, so ship
    % a help-only M file with the same name. The MEX file takes precedence at call time.
    file = fopen(fullfile(inst, 'ricemath_special_mex.m'), 'w');
    assert(file >= 0, 'cannot write MEX help file');
    close_file = onCleanup(@() fclose(file));
    fprintf(file, 'function varargout = ricemath_special_mex(varargin)\n');
    fprintf(file, '    %% RICEMATH_SPECIAL_MEX Native gateway for the special functions.\n');
    fprintf(file, '    %%   This M file only holds help text. The MEX file runs.\n');
    fprintf(file, '    error(''ricemath_special_mex:missing'', ''MEX file not found'');\n');
    fprintf(file, 'end\n');
end

function check_destination(destination, root)
    % Resolve existing ancestors too, so a symlink cannot point staging into the tree.
    ancestor = destination;
    while ~exist(ancestor, 'dir')
        parent = fileparts(ancestor);
        assert(~strcmp(parent, ancestor), 'cannot resolve output directory');
        ancestor = parent;
    end
    ancestor = canonicalize_file_name(ancestor);
    assert(~strcmp(ancestor, root) && ...
           ~strncmp(ancestor, [root filesep()], numel(root) + 1), ...
           'package output directory must be outside the repository');
end

function quoted = shell_quote(value)
    quoted = ['''' strrep(value, '''', '''"''"''') ''''];
end
