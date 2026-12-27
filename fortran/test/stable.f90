! Replays tests/data/stable.dat and stable_f32.dat through the stable-helper wrappers
! (cosm1, expit, exprel, hypot3, log1mexp, log1pexp, log1pmx, log_expit, logaddexp, logit).
! A row with ERR must give a status that is not 0. The bound is the one of the Perl test:
! 2 eps |want| + tiny eps + eps scale. The data folder is the first argument or the variable
! RICEMATH_SPECIAL_DATA (default: ../tests/data).
program stable
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan, ieee_positive_inf, ieee_is_nan
  use ricemath_special
  implicit none
  character(len=1024) :: dir
  integer :: failures, checked, errors_seen
  logical :: measured_seen(6) = .false.
  character(len=8), parameter :: measured_names(6) = &
    [character(len=8) :: "log1pexp", "logit", "expit", "sinc", "exprel", "xlogy"]

  failures = 0
  checked = 0
  errors_seen = 0
  call get_command_argument(1, dir)
  if (len_trim(dir) == 0) call get_environment_variable('RICEMATH_SPECIAL_DATA', dir)
  if (len_trim(dir) == 0) dir = '../tests/data'

  call replay(trim(dir)//'/stable.dat', .false.)
  call replay(trim(dir)//'/stable_f32.dat', .true.)
  call check(checked > 1500, 'enough rows were checked')
  call check(errors_seen > 5, 'enough error rows were checked')
  call check(all(measured_seen), 'all stable measured functions replayed')
  call invalid_inputs()

  if (failures /= 0) stop 1
  print '(a,i0,a)', 'stable: ok, ', checked, ' rows'

contains

  subroutine check(ok, label)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: label
    if (.not. ok) then
      failures = failures + 1
      print '(a)', 'stable: FAILED: '//label
    end if
  end subroutine check

  function num(s) result(v)
    character(len=*), intent(in) :: s
    real(c_double) :: v
    integer :: ios
    select case (trim(s))
    case ('nan')
      v = ieee_value(1.0_c_double, ieee_quiet_nan)
    case ('inf')
      v = ieee_value(1.0_c_double, ieee_positive_inf)
    case ('-inf')
      v = -ieee_value(1.0_c_double, ieee_positive_inf)
    case default
      read (s, *, iostat=ios) v
      if (ios /= 0) v = ieee_value(1.0_c_double, ieee_quiet_nan)
    end select
  end function num

  ! Split text at the first character c: head gets the part before, rest the part after.
  subroutine cut(s, c, head, rest)
    character(len=*), intent(in) :: s
    character(len=1), intent(in) :: c
    character(len=*), intent(out) :: head, rest
    integer :: p
    p = index(s, c)
    if (p == 0) then
      head = s
      rest = ''
    else
      head = s(:p - 1)
      rest = s(p + 1:)
    end if
  end subroutine cut

  subroutine replay(path, is32)
    character(len=*), intent(in) :: path
    logical, intent(in) :: is32
    character(len=1024) :: line, r1, r2, args, want
    character(len=64) :: name, t1, t2, t3, rest
    integer :: unit, ios, status
    real(c_double) :: a(3), got, w, eps, tiny_v, scale, bound
    logical :: ex, known
    inquire (file=path, exist=ex)
    call check(ex, 'data file exists: '//path)
    if (.not. ex) return
    eps = merge(2.0_c_double**(-23), 2.0_c_double**(-52), is32)
    tiny_v = merge(2.0_c_double**(-126), 2.0_c_double**(-1022), is32)
    open (newunit=unit, file=path, status='old', action='read')
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call cut(line, achar(9), name, r1)
      call cut(r1, achar(9), args, want)
      a = 0
      call cut(args, ',', t1, r2)
      call cut(r2, ',', t2, rest)
      call cut(rest, ',', t3, r2)
      a(1) = num(t1)
      if (len_trim(t2) > 0) a(2) = num(t2)
      if (len_trim(t3) > 0) a(3) = num(t3)
      call eval(trim(name), is32, a, got, status, known)
      if (.not. is32) call replay_measured(trim(name), a)
      if (.not. known) cycle
      if (trim(want) == 'ERR') then
        errors_seen = errors_seen + 1
        call check(status /= 0, trim(name)//' gives a status for '//trim(line))
        cycle
      end if
      checked = checked + 1
      call check(status == 0, trim(name)//' status for '//trim(line))
      w = num(want)
      if (ieee_is_nan(w)) then
        call check(ieee_is_nan(got), trim(name)//' nan for '//trim(line))
      else if (abs(w) > huge(w) .or. abs(got) > huge(got)) then
        call check(got == w, trim(name)//' inf for '//trim(line))
      else
        scale = 0
        if (trim(name) == 'logaddexp' .or. trim(name) == 'logsubexp') scale = max(abs(a(1)), abs(a(2)))
        if (trim(name) == 'logsumexp') scale = maxval(abs(a))
        bound = 2 * eps * abs(w) + tiny_v * eps + eps * scale
        call check(abs(got - w) <= bound, trim(name)//' value for '//trim(line))
      end if
    end do
    close (unit)
  end subroutine replay

  ! Given oracle input rows, measured overloads preserve nominal bits and zero spread.
  subroutine replay_measured(name, a)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: a(3)
    type(measured) :: x, y
    type(measured_result) :: result
    real(c_double) :: plain
    integer :: status, nominal_status
    logical :: known
    x = measured(a(1), 0.0_c_double); y = measured(a(2), 0.0_c_double)
    select case (name)
    case ('log1pexp'); call rm_log1pexp(x, result, status)
    case ('logit'); call rm_logit(x, result, status)
    case ('expit'); call rm_expit(x, result, status)
    case ('sinc'); call rm_sinc(x, result, status)
    case ('exprel'); call rm_exprel(x, result, status)
    case ('xlogy'); call rm_xlogy(x, y, result, status)
    case default; return
    end select
    call eval(name, .false., a, plain, nominal_status, known)
    if (nominal_status /= 0 .or. status /= 0) return
    measured_seen = measured_seen .or. measured_names == name
    call check(transfer(result%value, 0_c_int64_t) == transfer(plain, 0_c_int64_t), name//' measured bits')
    call check(result%std_dev == 0.0_c_double, name//' exact spread')
  end subroutine replay_measured

  subroutine eval(name, is32, a, r, status, known)
    character(len=*), intent(in) :: name
    logical, intent(in) :: is32
    real(c_double), intent(in) :: a(3)
    real(c_double), intent(out) :: r
    integer, intent(out) :: status
    logical, intent(out) :: known
    real(c_float) :: r32
    r = 0
    status = 0
    known = .true.
    select case (name)
    case ('cosm1')
      if (is32) then
        call rm_cosm1(real(a(1), c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_cosm1(a(1), r, status)
      end if
    case ('expit')
      if (is32) then
        call rm_expit(real(a(1), c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_expit(a(1), r, status)
      end if
    case ('exprel')
      if (is32) then
        call rm_exprel(real(a(1), c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_exprel(a(1), r, status)
      end if
    case ('log1mexp')
      if (is32) then
        call rm_log1mexp(real(a(1), c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_log1mexp(a(1), r, status)
      end if
    case ('log1pexp')
      if (is32) then
        call rm_log1pexp(real(a(1), c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_log1pexp(a(1), r, status)
      end if
    case ('log1pmx')
      if (is32) then
        call rm_log1pmx(real(a(1), c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_log1pmx(a(1), r, status)
      end if
    case ('log_expit')
      if (is32) then
        call rm_log_expit(real(a(1), c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_log_expit(a(1), r, status)
      end if
    case ('logit')
      if (is32) then
        call rm_logit(real(a(1), c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_logit(a(1), r, status)
      end if
    case ('logaddexp')
      if (is32) then
        call rm_logaddexp(real(a(1), c_float), real(a(2), c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_logaddexp(a(1), a(2), r, status)
      end if
    case ('hypot3')
      if (is32) then
        call rm_hypot3(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_hypot3(a(1), a(2), a(3), r, status)
      end if
    case ('sinc')
      if (is32) then
        call rm_sinc(real(a(1), c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_sinc(a(1), r, status)
      end if
    case ('sinc_pi')
      if (is32) then
        call rm_sinc_pi(real(a(1), c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_sinc_pi(a(1), r, status)
      end if
    case ('sqrt1pm1')
      if (is32) then
        call rm_sqrt1pm1(real(a(1), c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_sqrt1pm1(a(1), r, status)
      end if
    case ('entr')
      if (is32) then
        call rm_entr(real(a(1), c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_entr(a(1), r, status)
      end if
    case ('logsubexp')
      if (is32) then
        call rm_logsubexp(real(a(1), c_float), real(a(2), c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_logsubexp(a(1), a(2), r, status)
      end if
    case ('xlogy')
      if (is32) then
        call rm_xlogy(real(a(1), c_float), real(a(2), c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_xlogy(a(1), a(2), r, status)
      end if
    case ('xlog1py')
      if (is32) then
        call rm_xlog1py(real(a(1), c_float), real(a(2), c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_xlog1py(a(1), a(2), r, status)
      end if
    case ('rel_entr')
      if (is32) then
        call rm_rel_entr(real(a(1), c_float), real(a(2), c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_rel_entr(a(1), a(2), r, status)
      end if
    case ('powm1')
      if (is32) then
        call rm_powm1(real(a(1), c_float), real(a(2), c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_powm1(a(1), a(2), r, status)
      end if
    case ('logsumexp')
      if (is32) then
        call rm_logsumexp(real(a, c_float), r32, status)
        r = real(r32, c_double)
      else
        call rm_logsumexp(a, r, status)
      end if
    case default
      known = .false.
    end select
  end subroutine eval

  subroutine invalid_inputs()
    real(c_double) :: r, sg
    integer :: status
    type(rm_error_detail) :: det
    ! Given p = 2, when logit runs, then the status is invalid_input and the field is p.
    call rm_logit(2.0_c_double, r, status, det)
    call check(rm_error_kind(status) == rm_invalid_input, 'logit(2) is invalid_input')
    call check(rm_detail_field(det) == 'p', 'logit(2) names p')
    ! Given x = 1, when log1mexp runs, then the status is not 0.
    call rm_log1mexp(1.0_c_double, r, status)
    call check(status /= 0, 'log1mexp(1) gives a status')
    ! Given x and w of different sizes, when logsumexp_weighted runs, then the status is invalid_input.
    call rm_logsumexp_weighted([1.0_c_double, 2.0_c_double], [1.0_c_double], r, sg, status)
    call check(rm_error_kind(status) == rm_invalid_input, 'logsumexp_weighted size mismatch')
    call rm_logsumexp_weighted([1.0_c_double, 2.0_c_double], [1.0_c_double, 1.0_c_double], r, sg, status)
    call check(status == 0 .and. abs(r - log(exp(1.0_c_double) + exp(2.0_c_double))) < 1.0e-14_c_double .and. sg > 0, &
               'logsumexp_weighted value')
    ! Given y < 0, when xlogy runs, then the status is not 0 or the value is NaN.
    call rm_xlogy(1.0_c_double, -1.0_c_double, r, status)
    call check(status /= 0 .or. ieee_is_nan(r), 'xlogy(1, -1) is an error or NaN')
  end subroutine invalid_inputs

end program stable
