function test_pkg()
    % TEST_PKG Build and load the archive using only a temporary installation.
    %   Run through run_tests or test('test_pkg').
    % Copyright (c) 2026 Kevin J. Rice
    root = fullfile(fileparts(mfilename('fullpath')), '..', '..');
    previous_path = path();
    [prefix, archprefix] = pkg('prefix');
    list = pkg('local_list');
    global_list = pkg('global_list');
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() restore(folder, previous_path, prefix, archprefix, ...
                                    list, global_list));
    addpath(fullfile(root, 'matlab', 'pkg'));
    archive = build_pkg(fullfile(folder, 'build'), which('ricemath_special_mex'));
    assert(exist(archive, 'file'), 2);
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('global_list', fullfile(folder, 'global_packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(which('ricemath_special_mex')));
    clear ricemath_special_mex;
    pkg('load', 'ricemath-special');
    assert(strncmp(which('ricemath_special_mex'), folder, numel(folder)));
    assert(strncmp(which('ricemath.special.gamma'), folder, numel(folder)));
    assert(ricemath.special.gamma(5), 24, 1e-12);
    assert(ricemath.special.gamma(single(5)), single(24), single(1e-5));
    assert(ricemath.special.version(), '0.1.0');
    pkg('unload', 'ricemath-special');
    pkg('uninstall', '-local', 'ricemath-special');
end

function restore(folder, previous_path, prefix, archprefix, list, global_list)
    % Restore session state even when installation or a package assertion fails.
    clear ricemath_special_mex;
    path(previous_path);
    pkg('prefix', prefix, archprefix);
    pkg('local_list', list);
    pkg('global_list', global_list);
    if exist(folder, 'dir')
        rmdir(folder, 's');
    end
end

%!test
%! % Given a built MEX, when packaged and installed, then isolated calls work.
%! test_pkg();
