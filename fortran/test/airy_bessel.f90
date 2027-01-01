! Replays the airy and bessel rows of tests/data through the new Fortran wrappers.
! Each row is compared at k eps scale (the bound of the Rust tests). Rows with an
! error name must give a status that is not 0. The data folder is the first argument
! or the variable RICEMATH_SPECIAL_DATA (default: ../tests/data).
program airy_bessel
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  use ricemath_special
  implicit none
  character(len=1024) :: dir
  integer :: failures, checked, errors_seen
  real(c_double), parameter :: eps64 = 2.220446049250313e-16_c_double
  real(c_double), parameter :: eps32 = 1.1920928955078125e-07_c_double

  failures = 0
  checked = 0
  errors_seen = 0
  call get_command_argument(1, dir)
  if (len_trim(dir) == 0) call get_environment_variable('RICEMATH_SPECIAL_DATA', dir)
  if (len_trim(dir) == 0) dir = '../tests/data'

  call replay(trim(dir)//'/airy/airy.tsv', .false.)
  call replay(trim(dir)//'/bessel/bessel.tsv', .false.)
  call replay(trim(dir)//'/airy/airy_f32.tsv', .true.)
  call replay(trim(dir)//'/bessel/bessel_f32.tsv', .true.)
  call check(checked > 500, 'enough rows were checked')
  call check(errors_seen > 20, 'enough invalid-input rows were checked')
  call invalid_inputs()

  if (failures /= 0) stop 1
  print '(a,i0,a)', 'airy_bessel: ok, ', checked, ' rows'

contains

  subroutine check(ok, label)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: label
    if (.not. ok) then
      failures = failures + 1
      print '(a)', 'airy_bessel: FAILED: '//label
    end if
  end subroutine check

  subroutine split(line, f, nf)
    character(len=*), intent(in) :: line
    character(len=64), intent(out) :: f(10)
    integer, intent(out) :: nf
    integer :: i, start
    f = ''
    nf = 0
    start = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line)) then
        nf = nf + 1
        if (nf <= 10) f(nf) = line(start:len_trim(line))
      else if (line(i:i) == achar(9)) then
        nf = nf + 1
        if (nf <= 10) f(nf) = line(start:i - 1)
        start = i + 1
      end if
    end do
  end subroutine split

  function num(s) result(v)
    character(len=*), intent(in) :: s
    real(c_double) :: v
    integer :: ios
    read (s, *, iostat=ios) v
    if (ios /= 0) v = ieee_value(1.0_c_double, ieee_quiet_nan)
  end function num

  subroutine replay(path, is32)
    character(len=*), intent(in) :: path
    logical, intent(in) :: is32
    character(len=1024) :: line
    character(len=64) :: f(10)
    integer :: unit, ios, nf, n, status, ierr
    real(c_double) :: x, got, eps
    logical :: ex
    inquire (file=path, exist=ex)
    call check(ex, 'data file exists: '//path)
    if (.not. ex) return
    open (newunit=unit, file=path, status='old', action='read')
    eps = merge(eps32, eps64, is32)
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call split(line, f, nf)
      if (f(1)(1:4) == 'airy') then
        n = 0
        x = num(f(2))
        call eval(trim(f(1)), is32, n, x, got, status, ierr)
        call finish(trim(f(1)), trim(line), ierr, status, got, eps, f(3), f(4), f(6), f(7))
      else if (f(1)(1:9) == 'spherical') then
        n = nint(num(f(2)))
        x = num(f(3))
        call eval(trim(f(1)), is32, n, x, got, status, ierr)
        call finish(trim(f(1)), trim(line), ierr, status, got, eps, f(4), f(5), f(7), f(8))
      else if (f(1)(1:6) == 'bessel') then
        n = nint(num(f(2)))
        x = num(f(3))
        call eval(trim(f(1)), is32, n, x, got, status, ierr)
        call finish(trim(f(1)), trim(line), ierr, status, got, eps, f(4), f(5), f(7), f(8))
      end if
    end do
    close (unit)
  end subroutine replay

  subroutine finish(name, line, ierr, status, got, eps, err, ostr, sstr, kstr)
    character(len=*), intent(in) :: name, line, err, ostr, sstr, kstr
    integer, intent(in) :: ierr, status
    real(c_double), intent(in) :: got, eps
    real(c_double) :: o, scale, k, bound
    if (ierr /= 0) return
    if (trim(err) /= '-') then
      errors_seen = errors_seen + 1
      call check(status /= 0, name//' gives a status for '//trim(err))
      return
    end if
    o = num(ostr)
    scale = num(sstr)
    k = num(kstr)
    bound = k * eps * scale
    checked = checked + 1
    call check(status == 0, name//' status for '//line)
    if (.not. (abs(got - o) <= bound)) call check(.false., name//' value for '//line)
  end subroutine finish

  ! ierr is 1 when the name is not one of the new functions (the row is skipped).
  subroutine eval(name, is32, n, x, r, status, ierr)
    character(len=*), intent(in) :: name
    logical, intent(in) :: is32
    integer, intent(in) :: n
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: r
    integer, intent(out) :: status, ierr
    real(c_float) :: r32, v32(4)
    real(c_double) :: v64(4)
    real(c_double), allocatable :: b64(:)
    real(c_float), allocatable :: b32(:)
    r = 0
    status = 0
    ierr = 0
    select case (name)
    case ('bessel_in')
      if (is32) then
        call rm_bessel_in(int(n, c_int32_t), real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_bessel_in(int(n, c_int32_t), x, r, status)
      end if
    case ('bessel_ine')
      if (is32) then
        call rm_bessel_ine(int(n, c_int32_t), real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_bessel_ine(int(n, c_int32_t), x, r, status)
      end if
    case ('bessel_jn')
      if (is32) then
        call rm_bessel_jn(int(n, c_int32_t), real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_bessel_jn(int(n, c_int32_t), x, r, status)
      end if
    case ('bessel_kn')
      if (is32) then
        call rm_bessel_kn(int(n, c_int32_t), real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_bessel_kn(int(n, c_int32_t), x, r, status)
      end if
    case ('bessel_kne')
      if (is32) then
        call rm_bessel_kne(int(n, c_int32_t), real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_bessel_kne(int(n, c_int32_t), x, r, status)
      end if
    case ('bessel_yn')
      if (is32) then
        call rm_bessel_yn(int(n, c_int32_t), real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_bessel_yn(int(n, c_int32_t), x, r, status)
      end if
    case ('airy_ai')
      if (is32) then
        call rm_airy_ai(real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_airy_ai(x, r, status)
      end if
    case ('airy_aip')
      if (is32) then
        call rm_airy_aip(real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_airy_aip(x, r, status)
      end if
    case ('airy_bi')
      if (is32) then
        call rm_airy_bi(real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_airy_bi(x, r, status)
      end if
    case ('airy_bip')
      if (is32) then
        call rm_airy_bip(real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_airy_bip(x, r, status)
      end if
    case ('airy_aie')
      if (is32) then
        call rm_airy_aie(real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_airy_aie(x, r, status)
      end if
    case ('airy_aipe')
      if (is32) then
        call rm_airy_aipe(real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_airy_aipe(x, r, status)
      end if
    case ('airy_bie')
      if (is32) then
        call rm_airy_bie(real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_airy_bie(x, r, status)
      end if
    case ('airy_bipe')
      if (is32) then
        call rm_airy_bipe(real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_airy_bipe(x, r, status)
      end if
    case ('bessel_j0')
      if (is32) then
        call rm_bessel_j0(real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_bessel_j0(x, r, status)
      end if
    case ('bessel_j1')
      if (is32) then
        call rm_bessel_j1(real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_bessel_j1(x, r, status)
      end if
    case ('bessel_y0')
      if (is32) then
        call rm_bessel_y0(real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_bessel_y0(x, r, status)
      end if
    case ('bessel_y1')
      if (is32) then
        call rm_bessel_y1(real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_bessel_y1(x, r, status)
      end if
    case ('bessel_i0')
      if (is32) then
        call rm_bessel_i0(real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_bessel_i0(x, r, status)
      end if
    case ('bessel_i1')
      if (is32) then
        call rm_bessel_i1(real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_bessel_i1(x, r, status)
      end if
    case ('bessel_i0e')
      if (is32) then
        call rm_bessel_i0e(real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_bessel_i0e(x, r, status)
      end if
    case ('bessel_i1e')
      if (is32) then
        call rm_bessel_i1e(real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_bessel_i1e(x, r, status)
      end if
    case ('bessel_k0')
      if (is32) then
        call rm_bessel_k0(real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_bessel_k0(x, r, status)
      end if
    case ('bessel_k1')
      if (is32) then
        call rm_bessel_k1(real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_bessel_k1(x, r, status)
      end if
    case ('bessel_k0e')
      if (is32) then
        call rm_bessel_k0e(real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_bessel_k0e(x, r, status)
      end if
    case ('bessel_k1e')
      if (is32) then
        call rm_bessel_k1e(real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_bessel_k1e(x, r, status)
      end if
    case ('airy')
      if (is32) then
        call rm_airy(real(x, c_float), v32, status)
        r = real(v32(1), c_double)
      else
        call rm_airy(x, v64, status)
        r = v64(1)
      end if
    case ('airy_scaled')
      if (is32) then
        call rm_airy_scaled(real(x, c_float), v32, status)
        r = real(v32(1), c_double)
      else
        call rm_airy_scaled(x, v64, status)
        r = v64(1)
      end if
    case ('bessel_j_fill')
      allocate (b64(n + 1), b32(n + 1))
      if (is32) then
        call rm_bessel_j_fill(real(x, c_float), b32, status)
        r = real(b32(n + 1), c_double)
      else
        call rm_bessel_j_fill(x, b64, status)
        r = b64(n + 1)
      end if
      deallocate (b64, b32)
    case ('bessel_y_fill')
      allocate (b64(n + 1), b32(n + 1))
      if (is32) then
        call rm_bessel_y_fill(real(x, c_float), b32, status)
        r = real(b32(n + 1), c_double)
      else
        call rm_bessel_y_fill(x, b64, status)
        r = b64(n + 1)
      end if
      deallocate (b64, b32)
    case ('bessel_i_fill')
      allocate (b64(n + 1), b32(n + 1))
      if (is32) then
        call rm_bessel_i_fill(real(x, c_float), b32, status)
        r = real(b32(n + 1), c_double)
      else
        call rm_bessel_i_fill(x, b64, status)
        r = b64(n + 1)
      end if
      deallocate (b64, b32)
    case ('bessel_ie_fill')
      allocate (b64(n + 1), b32(n + 1))
      if (is32) then
        call rm_bessel_ie_fill(real(x, c_float), b32, status)
        r = real(b32(n + 1), c_double)
      else
        call rm_bessel_ie_fill(x, b64, status)
        r = b64(n + 1)
      end if
      deallocate (b64, b32)
    case ('bessel_k_fill')
      allocate (b64(n + 1), b32(n + 1))
      if (is32) then
        call rm_bessel_k_fill(real(x, c_float), b32, status)
        r = real(b32(n + 1), c_double)
      else
        call rm_bessel_k_fill(x, b64, status)
        r = b64(n + 1)
      end if
      deallocate (b64, b32)
    case ('bessel_ke_fill')
      allocate (b64(n + 1), b32(n + 1))
      if (is32) then
        call rm_bessel_ke_fill(real(x, c_float), b32, status)
        r = real(b32(n + 1), c_double)
      else
        call rm_bessel_ke_fill(x, b64, status)
        r = b64(n + 1)
      end if
      deallocate (b64, b32)
    case ('airy_ai_zeros')
      allocate (b64(nint(x)), b32(nint(x)))
      if (is32) then
        call rm_airy_ai_zeros(b32, status)
        r = real(b32(nint(x)), c_double)
      else
        call rm_airy_ai_zeros(b64, status)
        r = b64(nint(x))
      end if
      deallocate (b64, b32)
    case ('airy_aip_zeros')
      allocate (b64(nint(x)), b32(nint(x)))
      if (is32) then
        call rm_airy_aip_zeros(b32, status)
        r = real(b32(nint(x)), c_double)
      else
        call rm_airy_aip_zeros(b64, status)
        r = b64(nint(x))
      end if
      deallocate (b64, b32)
    case ('airy_bi_zeros')
      allocate (b64(nint(x)), b32(nint(x)))
      if (is32) then
        call rm_airy_bi_zeros(b32, status)
        r = real(b32(nint(x)), c_double)
      else
        call rm_airy_bi_zeros(b64, status)
        r = b64(nint(x))
      end if
      deallocate (b64, b32)
    case ('airy_bip_zeros')
      allocate (b64(nint(x)), b32(nint(x)))
      if (is32) then
        call rm_airy_bip_zeros(b32, status)
        r = real(b32(nint(x)), c_double)
      else
        call rm_airy_bip_zeros(b64, status)
        r = b64(nint(x))
      end if
      deallocate (b64, b32)
    case ('spherical_bessel_j')
      if (is32) then
        call rm_spherical_bessel_j(int(n, c_int32_t), real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_spherical_bessel_j(int(n, c_int32_t), x, r, status)
      end if
    case ('spherical_bessel_y')
      if (is32) then
        call rm_spherical_bessel_y(int(n, c_int32_t), real(x, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_spherical_bessel_y(int(n, c_int32_t), x, r, status)
      end if
    case default
      ierr = 1
    end select
  end subroutine eval

  subroutine invalid_inputs()
    real(c_double) :: r, v(4), b(3), nan
    real(c_float) :: r32
    integer :: status
    type(rm_error_detail) :: det
    nan = ieee_value(1.0_c_double, ieee_quiet_nan)
    ! Given NaN, when a new function is called, then the status is invalid_input and names x.
    call rm_airy_ai(nan, r, status, det)
    call check(rm_error_kind(status) == rm_invalid_input, 'airy_ai(nan) is invalid_input')
    call check(rm_detail_field(det) == 'x', 'airy_ai(nan) names x')
    call rm_airy(nan, v, status)
    call check(rm_error_kind(status) == rm_invalid_input, 'airy(nan) is invalid_input')
    call rm_bessel_j0(nan, r, status)
    call check(rm_error_kind(status) == rm_invalid_input, 'bessel_j0(nan) is invalid_input')
    call rm_bessel_j0(real(nan, c_float), r32, status)
    call check(rm_error_kind(status) == rm_invalid_input, 'single bessel_j0(nan) is invalid_input')
    call rm_bessel_j_fill(nan, b, status)
    call check(rm_error_kind(status) == rm_invalid_input, 'bessel_j_fill(nan) is invalid_input')
    ! Given a negative order or NaN, when a spherical Bessel function is called, then the status
    ! is invalid_input.
    call rm_spherical_bessel_j(-1_c_int32_t, 1.0_c_double, r, status)
    call check(rm_error_kind(status) == rm_invalid_input, 'spherical_bessel_j(-1) is invalid_input')
    call rm_spherical_bessel_y(2_c_int32_t, nan, r, status)
    call check(rm_error_kind(status) == rm_invalid_input, 'spherical_bessel_y(nan) is invalid_input')
    ! Given a good input, when a result is read, then status is 0.
    call rm_airy_ai_zeros(b, status)
    call check(status == 0 .and. abs(b(1) + 2.338107410459767_c_double) < 1.0e-14_c_double, 'first zero of Ai')
  end subroutine invalid_inputs

end program airy_bessel
