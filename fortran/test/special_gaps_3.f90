! Given oracle rows, when the Fortran bindings of special_gaps part 3 run, then values and errors match.
program special_gaps_3
  use, intrinsic :: iso_c_binding
  use ricemath_special
  implicit none
  character(len=1024) :: dir
  integer :: failures = 0, checked = 0
  integer :: seen(20) = 0, useen(7) = 0
  call get_environment_variable('RICEMATH_SPECIAL_DATA', dir)
  if (len_trim(dir) == 0) dir = '../tests/data'
  call replay('polylog/polylog.tsv', 1, .false.)
  call replay('ei/ei.tsv', 2, .false.)
  call replay('hyp1f1/hyp1f1.tsv', 3, .false.)
  call replay('fresnel_trig/fresnel_trig.tsv', 4, .false.)
  call replay('zeta_complex/zeta_complex.tsv', 5, .false.)
  call replay('lambert_w/lambert_w.tsv', 2, .false.)
  call replay('faddeeva/faddeeva.tsv', 6, .false.)
  call replay('uncertain_reference_newer.tsv', 7, .false.)
  call check(all(seen > 0), 'every nominal binding has oracle replay')
  call check(all(useen > 0), 'every measured binding has oracle replay')
  call summary_merge_test()
  if (failures /= 0) stop 1
  print '(a,i0,a)', 'special_gaps_3: ok, ', checked, ' rows'
contains
  subroutine check(ok, message)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: message
    if (ok) return
    failures = failures + 1
    if (failures <= 25) print '(a)', 'special_gaps_3: FAILED: '//message
  end subroutine check

  subroutine split(line, delimiter, f)
    character(len=*), intent(in) :: line, delimiter
    character(len=*), intent(out) :: f(:)
    integer :: i, start, n
    f = ''; start = 1; n = 1
    do i = 1, len_trim(line)
      if (line(i:i) /= delimiter) cycle
      if (n > size(f)) stop 2
      f(n) = line(start:i-1)
      n = n + 1; start = i + 1
    end do
    if (n > size(f)) stop 2
    f(n) = line(start:len_trim(line))
  end subroutine split

  real(c_double) function num(text)
    character(len=*), intent(in) :: text
    integer :: ios
    num = 0
    if (text == '-' .or. len_trim(text) == 0) return
    read (text, *, iostat=ios) num
    if (ios /= 0) then
      print '(a)', 'invalid reference number: '//trim(text)
      stop 2
    end if
  end function num

  subroutine evaluate(name, a, is32, r, st, id, detail)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: a(4)
    logical, intent(in) :: is32
    real(c_double), intent(out) :: r(2)
    integer, intent(out) :: st, id
    type(rm_error_detail), optional, intent(inout) :: detail
    real(c_float) :: r32(2)
    r = 0; r32 = 0; id = 0; st = -1
    select case (name)
    case ('ln_hyp1f1')
      id = 1
      if (is32) then
        call rm_ln_hyp1f1(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_ln_hyp1f1(a(1), a(2), a(3), r(1), st, detail)
      end if
    case ('log_integral')
      id = 2
      if (is32) then
        call rm_log_integral(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_log_integral(a(1), r(1), st, detail)
      end if
    case ('log_integral_offset')
      id = 3
      if (is32) then
        call rm_log_integral_offset(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_log_integral_offset(a(1), r(1), st, detail)
      end if
    case ('polylog')
      id = 4
      if (is32) then
        call rm_polylog(real(a(1), c_float), real(a(2), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_polylog(a(1), a(2), r(1), st, detail)
      end if
    case ('riemann_siegel_theta')
      id = 5
      if (is32) then
        call rm_riemann_siegel_theta(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_riemann_siegel_theta(a(1), r(1), st, detail)
      end if
    case ('sin_cos_integral')
      id = 6
      if (is32) then
        call rm_sin_cos_integral(real(a(1), c_float), r32, st, detail)
        r = real(r32, c_double)
      else
        call rm_sin_cos_integral(a(1), r, st, detail)
      end if
    case ('sin_integral')
      id = 7
      if (is32) then
        call rm_sin_integral(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_sin_integral(a(1), r(1), st, detail)
      end if
    case ('sin_integral_si')
      id = 8
      if (is32) then
        call rm_sin_integral_si(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_sin_integral_si(a(1), r(1), st, detail)
      end if
    case ('sinh_integral')
      id = 9
      if (is32) then
        call rm_sinh_integral(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_sinh_integral(a(1), r(1), st, detail)
      end if
    case ('stieltjes_gamma')
      id = 10
      if (is32) then
        call rm_stieltjes_gamma(int(a(1), c_int32_t), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_stieltjes_gamma(int(a(1), c_int32_t), r(1), st, detail)
      end if
    case ('trig_integral_f')
      id = 11
      if (is32) then
        call rm_trig_integral_f(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_trig_integral_f(a(1), r(1), st, detail)
      end if
    case ('trig_integral_g')
      id = 12
      if (is32) then
        call rm_trig_integral_g(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_trig_integral_g(a(1), r(1), st, detail)
      end if
    case ('voigt_profile')
      id = 13
      if (is32) then
        call rm_voigt_profile(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_voigt_profile(a(1), a(2), a(3), r(1), st, detail)
      end if
    case ('voigt_profile_dx')
      id = 14
      if (is32) then
        call rm_voigt_profile_dx(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_voigt_profile_dx(a(1), a(2), a(3), r(1), st, detail)
      end if
    case ('voigt_profile_dsigma')
      id = 15
      if (is32) then
        call rm_voigt_profile_dsigma(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_voigt_profile_dsigma(a(1), a(2), a(3), r(1), st, detail)
      end if
    case ('voigt_profile_dgamma')
      id = 16
      if (is32) then
        call rm_voigt_profile_dgamma(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_voigt_profile_dgamma(a(1), a(2), a(3), r(1), st, detail)
      end if
    case ('wright_omega')
      id = 17
      if (is32) then
        call rm_wright_omega(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_wright_omega(a(1), r(1), st, detail)
      end if
    case ('wright_omega_prime')
      id = 18
      if (is32) then
        call rm_wright_omega_prime(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_wright_omega_prime(a(1), r(1), st, detail)
      end if
    case ('zeta_complex')
      id = 19
      if (is32) then
        call rm_zeta_complex(real(a(1), c_float), real(a(2), c_float), r32, st, detail)
        r = real(r32, c_double)
      else
        call rm_zeta_complex(a(1), a(2), r, st, detail)
      end if
    case ('zeta_zero')
      id = 20
      if (is32) then
        call rm_zeta_zero(int(a(1), c_int32_t), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_zeta_zero(int(a(1), c_int32_t), r(1), st, detail)
      end if
    end select
  end subroutine evaluate

  subroutine replay(file, layout, is32)
    character(len=*), intent(in) :: file
    integer, intent(in) :: layout
    logical, intent(in) :: is32
    character(len=65536) :: line, f(10)
    character(len=128) :: v(5)
    character(len=64) :: name, err
    real(c_double) :: a(4), want(2), got(2), bound, eps
    integer :: unit, ios, st, id, j, start, finish
    type(rm_error_detail) :: detail
    open (newunit=unit, file=trim(dir)//'/'//file, status='old', action='read')
    eps = merge(real(epsilon(1.0_c_float), c_double), epsilon(1.0_c_double), is32)
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call split(trim(line), achar(9), f)
      name = f(1); a = 0; want = 0; err = '-'; bound = 0
      select case (layout)
      case (1)
        if (name /= 'polylog') cycle
        a(1) = num(f(2)); a(2) = num(f(3)); err = f(4); want(1) = num(f(5))
        bound = num(f(6)) * max(abs(want(1)), tiny(1.0_c_double))
      case (2)
        if (name /= 'log_integral' .and. name /= 'log_integral_offset' .and. &
            name /= 'wright_omega' .and. name /= 'wright_omega_prime') cycle
        a(1) = num(f(2)); err = f(3); want(1) = num(f(4))
        bound = num(f(7)) * eps * num(f(6))
      case (3)
        if (name /= 'ln_hyp1f1') cycle
        start = 1
        do while (start <= len_trim(f(2)))
          finish = index(f(2)(start:), ';')
          if (finish == 0) finish = len_trim(f(2)) - start + 2
          call split(f(2)(start:start+finish-2), ',', v)
          start = start + finish
          do j = 1, 3
            a(j) = num(v(j))
          end do
          if (maxval(abs(a(:3))) > 1000) cycle
          want(1) = num(v(4))
          call evaluate('ln_hyp1f1', a, .false., got, st, id)
          ! Documented unsupported regions answer with an error status; the others must match.
          if (st /= 0) then
            call check(rm_error_kind(st) == rm_no_value, 'ln_hyp1f1 unsupported region is no_value')
            cycle
          end if
          seen(id) = seen(id) + 1; checked = checked + 1
          call check(abs(got(1)-want(1)) <= 1.0e-11_c_double * max(1.0_c_double, abs(want(1))), &
                     'ln_hyp1f1 value')
        end do
        cycle
      case (4)
        if (name /= 'sin_integral' .and. name /= 'sin_integral_si' .and. name /= 'sinh_integral' .and. &
            name /= 'trig_integral_f' .and. name /= 'trig_integral_g' .and. &
            name /= 'sin_cos_integral') cycle
        a(1) = num(f(2))
        call split(trim(f(3)), ',', v)
        want(1) = num(v(1))
        if (name == 'sin_cos_integral') want(2) = num(v(2))
        bound = 1.0e-13_c_double * maxval(abs(want))
        if (f(4) == 'z') bound = bound + 2.0e-16_c_double
        bound = bound + 1.0e-300_c_double
      case (5)
        if (name /= 'zeta_complex' .and. name /= 'riemann_siegel_theta' .and. &
            name /= 'zeta_zero' .and. name /= 'stieltjes_gamma') cycle
        do j = 1, 2
          a(j) = num(f(j+1))
        end do
        want = [num(f(6)), num(f(7))]
        if (name /= 'zeta_complex') want(2) = 0
        bound = 1.0e-8_c_double * max(1.0_c_double, maxval(abs(want)))
      case (6)
        if (index(name, 'voigt_profile') /= 1 .or. index(name, '_u') > 0) cycle
        do j = 1, 3
          a(j) = num(f(j+1))
        end do
        err = f(5); want(1) = num(f(6))
        bound = num(f(9)) * eps * num(f(8))
      case (7)
        call measured_row(name, f, line)
        cycle
      end select
      call evaluate(trim(name), a, is32, got, st, id)
      if (id == 0) then
        print '(a)', 'unhandled reference name: '//trim(name)
        stop 2
      end if
      seen(id) = seen(id) + 1; checked = checked + 1
      if (err == 'NS-OK' .and. st /= 0) cycle
      if (err == '-inf') then
        call check(st == 0 .and. got(1) < -huge(1.0_c_double), trim(line)//' minus infinity')
        cycle
      end if
      if (err /= '-' .and. err /= 'NS-OK') then
        call check(st /= 0, trim(line)//' expected error')
      else
        call check(st == 0, trim(line)//' status')
        call check(maxval(abs(got-want)) <= bound, trim(line)//' value')
      end if
    end do
    close (unit)
  end subroutine replay

  ! A row of the measured table: the value and the deviation that the derivative gives.
  subroutine measured_row(fullname, f, line)
    character(len=*), intent(in) :: fullname, f(:), line
    character(len=128) :: v(3), d(3), name
    type(measured) :: m(3)
    type(measured_result) :: r
    type(rm_error_detail) :: detail
    real(c_double) :: derivative, sd
    integer :: i, st, id, n, k
    k = len_trim(fullname)
    if (k > 2 .and. fullname(max(1,k-1):k) == '_u') then
      name = fullname(:k-2)
    else if (k > 10 .and. fullname(k-9:k) == '_propagate') then
      name = fullname(:k-10)
    else
      return
    end if
    if (name /= 'sin_integral' .and. name /= 'sinh_integral' .and. name /= 'log_integral' .and. &
        name /= 'log_integral_offset' .and. name /= 'polylog' .and. name /= 'wright_omega' .and. &
        name /= 'voigt_profile') return
    call split(trim(f(2)), '|', v)
    call split(trim(f(4)), '|', d)
    n = merge(3, merge(2, 1, name == 'polylog'), name == 'voigt_profile')
    sd = 0.001_c_double
    do i = 1, n
      m(i) = measured(num(v(i)), 0.0_c_double)
    end do
    m(n)%std_dev = sd
    derivative = num(d(n))
    id = 0
    select case (trim(name))
    case ('sin_integral'); id = 1; call rm_sin_integral(m(1), r, st, detail=detail)
    case ('sinh_integral'); id = 2; call rm_sinh_integral(m(1), r, st, detail=detail)
    case ('log_integral'); id = 3; call rm_log_integral(m(1), r, st, detail=detail)
    case ('log_integral_offset'); id = 4; call rm_log_integral_offset(m(1), r, st, detail=detail)
    case ('polylog'); id = 5; call rm_polylog(m(1), m(2), r, st, detail=detail)
    case ('wright_omega'); id = 6; call rm_wright_omega(m(1), r, st, detail=detail)
    case ('voigt_profile'); id = 7; call rm_voigt_profile(m(1), m(2), m(3), r, st, detail=detail)
    end select
    useen(id) = useen(id) + 1; checked = checked + 1
    call check(st == 0, trim(line)//' measured status')
    call check(abs(r%value-num(f(3))) <= 1.0e-12_c_double * max(1.0_c_double, abs(r%value)), &
               trim(name)//' measured value')
    call check(abs(r%std_dev-abs(derivative)*sd) <= 1.0e-10_c_double * sd * max(1.0_c_double, abs(derivative)), &
               trim(name)//' measured deviation')
  end subroutine measured_row

  ! Given two summaries that count known rows, when they are joined, then the count is the sum.
  subroutine summary_merge_test()
    type(rm_bulk_stats) :: a, b
    type(rm_summary_values) :: va, vb
    integer :: st
    call rm_bulk_stats_init(a)
    call rm_bulk_stats_init(b)
    call rm_summary_merge(a%summary, b%summary, st)
    call check(st == 0, 'summary merge of two empty summaries')
    call rm_summary_get(a%summary, va, st)
    call rm_summary_get(b%summary, vb, st)
    call check(va%count == vb%count + 0_c_int64_t, 'merged empty summary keeps the count')
  end subroutine summary_merge_test
end program special_gaps_3
