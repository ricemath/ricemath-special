function test_pkg(folder, archive)
    % TEST_PKG Build and load the archive using only a temporary installation.
    %   The two-argument form runs installation in a separate Octave session.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 2
        install_package(folder, archive);
        return
    end
    root = fullfile(fileparts(mfilename('fullpath')), '..', '..');
    previous_path = path();
    folder = [tempname() ' package files'];
    mkdir(folder);
    cleanup = onCleanup(@() restore(folder, previous_path));
    addpath(fullfile(root, 'matlab', 'pkg'));
    archive = build_pkg(fullfile(folder, 'build'), which('ricemath_special_mex'));
    assert(exist(archive, 'file'), 2);
    check_archive(folder, archive, root);
    command = sprintf('addpath(''%s''); test_pkg(''%s'', ''%s'');', ...
                      strrep(fileparts(mfilename('fullpath')), '''', ''''''), ...
                      strrep(folder, '''', ''''''), strrep(archive, '''', ''''''));
    command = shell_quote(command);
    [status, output] = system(['octave --no-gui --no-window-system --norc --quiet --eval ' ...
                               command]);
    assert(status == 0, output);
end

function check_archive(folder, archive, root)
    % Check metadata, bundled licences and generated INDEX without touching the checkout.
    unpacked = fullfile(folder, 'unpacked');
    mkdir(unpacked);
    [status, output] = system(['tar -xzf ' shell_quote(archive) ' -C ' shell_quote(unpacked)]);
    assert(status == 0, output);
    cargo = fileread(fullfile(root, 'Cargo.toml'));
    version = regexp(cargo, 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
    package = fullfile(folder, 'unpacked', ['ricemath-special-' version{1}]);
    description = fileread(fullfile(package, 'DESCRIPTION'));
    assert(~isempty(strfind(description, ['Version: ' version{1}])));
    assert(~isempty(strfind(description, 'Name: ricemath-special')));
    assert(~isempty(strfind(description, 'License: MIT OR Apache-2.0')));
    assert(~isempty(strfind(description, 'Depends: octave (>= 8.0.0)')));
    copyright = regexp(fileread(fullfile(root, 'LICENSE-MIT')), ...
                       'Copyright[^\n]+', 'match', 'once');
    assert(~isempty(strfind(description, ['Author: ' copyright])));
    assert(~isempty(strfind(description, ['Maintainer: ' copyright])));
    for licence = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(fileread(fullfile(package, licence{1})), fileread(fullfile(root, licence{1})));
    end
    index = fileread(fullfile(package, 'INDEX'));
    names = ricemath_special_mex('functions');
    for k = 1:numel(names)
        assert(~isempty(strfind(index, [' ricemath.special.' names{k} sprintf('\n')])));
    end
    contents = dir(fullfile(folder, 'build'));
    assert(sort({contents.name}), sort({'.', '..', ['ricemath-special-' version{1} '.tar.gz']}));
end

function install_package(folder, archive)
    % Keep package registries and installed files inside the disposable folder.
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('global_list', fullfile(folder, 'global_packages'));
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('install', '-local', archive);
    pkg('load', 'ricemath-special');
    assert(strncmp(which('ricemath_special_mex'), folder, numel(folder)));
    assert(strncmp(which('ricemath.special.gamma'), folder, numel(folder)));
    assert(ricemath.special.gamma(5), 24, 1e-12);
    assert(ricemath.special.gamma(single(5)), single(24), single(1e-5));
    metadata = pkg('list', 'ricemath-special');
    assert(ricemath.special.version(), metadata{1}.version);
    pkg('unload', 'ricemath-special');
    clear ricemath_special_mex;
    pkg('uninstall', '-local', 'ricemath-special');
    assert(isempty(pkg('list', 'ricemath-special')));
end

function restore(folder, previous_path)
    % Restore the parent's path and remove all temporary build/install files.
    path(previous_path);
    if exist(folder, 'dir')
        rmdir(folder, 's');
    end
end

function quoted = shell_quote(value)
    % Keep temporary paths and commands intact as single shell arguments.
    quoted = ['''' strrep(value, '''', '''"''"''') ''''];
end

%!test
%! % Given a built MEX, when packaged and installed, then isolated calls work.
%! test_pkg();

%!test
%! % Given a checkout output path, when built, then staging is rejected before writing.
%! root = canonicalize_file_name(fullfile(fileparts(which('test_pkg')), '..', '..'));
%! previous = path();
%! cleanup = onCleanup(@() path(previous));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! destination = tempname(fullfile(root, 'matlab', 'pkg'));
%! try
%!   build_pkg(destination, which('ricemath_special_mex'));
%!   error('test_pkg:missed', 'checkout destination was accepted');
%! catch err
%!   assert(~isempty(strfind(err.message, 'outside the repository')), err.message);
%! end
%! assert(exist(destination, 'dir'), 0);
