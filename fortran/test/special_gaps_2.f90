! Given oracle rows, when the new bindings run, then values and errors match.
program special_gaps_2
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_special
  implicit none
  character(len=1024) :: dir
  integer :: failures = 0, checked = 0
  integer :: seen(24) = 0, useen(6) = 0
  call get_environment_variable('RICEMATH_SPECIAL_DATA', dir)
  if (len_trim(dir) == 0) dir = '../tests/data'
  call replay('polylog/polylog.tsv', 1, .false.)
  call replay('lambert_w/lambert_w.tsv', 2, .false.)
  call replay('lambert_w/lambert_w_f32.tsv', 2, .true.)
  call replay('fresnel_trig/fresnel_trig.tsv', 3, .false.)
  call replay('zeta_complex/zeta_complex.tsv', 4, .false.)
  call replay('uncertain_reference_newer.tsv', 5, .false.)
  call replay('uncertain_reference_newer.tsv', 5, .true.)
  call replay('hyp1f1/hyp1f1.tsv', 6, .false.)
  call replay('hyperu/hyperu.tsv', 6, .false.)
  call replay('hyp2f1/hyp2f1_core.tsv', 7, .false.)
  call check(all(seen > 0), 'every nominal binding has oracle replay')
  call check(all(useen > 0), 'every measured binding has oracle replay')
  call registry_and_errors()
  if (failures /= 0) stop 1
  print '(a,i0,a)', 'special_gaps_2: ok, ', checked, ' rows'
contains
  subroutine check(ok, message)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: message
    if (ok) return
    failures = failures + 1
    if (failures <= 25) print '(a)', 'special_gaps_2: FAILED: '//message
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
    if (text == '-') return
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
    case ('fermi_dirac_minus_half')
      id = 1
      if (is32) then
        call rm_fermi_dirac_minus_half(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_fermi_dirac_minus_half(a(1), r(1), st, detail)
      end if
    case ('fermi_dirac_half')
      id = 2
      if (is32) then
        call rm_fermi_dirac_half(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_fermi_dirac_half(a(1), r(1), st, detail)
      end if
    case ('fermi_dirac_three_halves')
      id = 3
      if (is32) then
        call rm_fermi_dirac_three_halves(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_fermi_dirac_three_halves(a(1), r(1), st, detail)
      end if
    case ('fresnel_c')
      id = 4
      if (is32) then
        call rm_fresnel_c(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_fresnel_c(a(1), r(1), st, detail)
      end if
    case ('fresnel_s')
      id = 5
      if (is32) then
        call rm_fresnel_s(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_fresnel_s(a(1), r(1), st, detail)
      end if
    case ('fresnel_f')
      id = 6
      if (is32) then
        call rm_fresnel_f(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_fresnel_f(a(1), r(1), st, detail)
      end if
    case ('fresnel_g')
      id = 7
      if (is32) then
        call rm_fresnel_g(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_fresnel_g(a(1), r(1), st, detail)
      end if
    case ('lambert_w0')
      id = 8
      if (is32) then
        call rm_lambert_w0(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_lambert_w0(a(1), r(1), st, detail)
      end if
    case ('lambert_wm1')
      id = 9
      if (is32) then
        call rm_lambert_wm1(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_lambert_wm1(a(1), r(1), st, detail)
      end if
    case ('lambert_w0_prime')
      id = 10
      if (is32) then
        call rm_lambert_w0_prime(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_lambert_w0_prime(a(1), r(1), st, detail)
      end if
    case ('lambert_wm1_prime')
      id = 11
      if (is32) then
        call rm_lambert_wm1_prime(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_lambert_wm1_prime(a(1), r(1), st, detail)
      end if
    case ('lambert_w0_branch')
      id = 12
      if (is32) then
        call rm_lambert_w0_branch(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_lambert_w0_branch(a(1), r(1), st, detail)
      end if
    case ('lambert_wm1_branch')
      id = 13
      if (is32) then
        call rm_lambert_wm1_branch(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_lambert_wm1_branch(a(1), r(1), st, detail)
      end if
    case ('lambert_w0_prime_branch')
      id = 14
      if (is32) then
        call rm_lambert_w0_prime_branch(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_lambert_w0_prime_branch(a(1), r(1), st, detail)
      end if
    case ('lambert_wm1_prime_branch')
      id = 15
      if (is32) then
        call rm_lambert_wm1_prime_branch(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_lambert_wm1_prime_branch(a(1), r(1), st, detail)
      end if
    case ('hardy_z')
      id = 16
      if (is32) then
        call rm_hardy_z(real(a(1), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_hardy_z(a(1), r(1), st, detail)
      end if
    case ('hyp1f1')
      id = 17
      if (is32) then
        call rm_hyp1f1(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_hyp1f1(a(1), a(2), a(3), r(1), st, detail)
      end if
    case ('hyp1f1_regularized')
      id = 18
      if (is32) then
        call rm_hyp1f1_regularized(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_hyp1f1_regularized(a(1), a(2), a(3), r(1), st, detail)
      end if
    case ('hyperu')
      id = 19
      if (is32) then
        call rm_hyperu(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_hyperu(a(1), a(2), a(3), r(1), st, detail)
      end if
    case ('hyp2f1')
      id = 20
      if (is32) then
        call rm_hyp2f1(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), real(a(4), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_hyp2f1(a(1), a(2), a(3), a(4), r(1), st, detail)
      end if
    case ('hyp2f1_regularized')
      id = 21
      if (is32) then
        call rm_hyp2f1_regularized(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), real(a(4), c_float), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_hyp2f1_regularized(a(1), a(2), a(3), a(4), r(1), st, detail)
      end if
    case ('fresnel')
      id = 22
      if (is32) then
        call rm_fresnel(real(a(1), c_float), r32, st, detail)
        r = real(r32, c_double)
      else
        call rm_fresnel(a(1), r, st, detail)
      end if
    case ('hurwitz_zeta_complex')
      id = 23
      if (is32) then
        call rm_hurwitz_zeta_complex(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32, st, detail)
        r = real(r32, c_double)
      else
        call rm_hurwitz_zeta_complex(a(1), a(2), a(3), r, st, detail)
      end if
    case ('gram_point')
      id = 24
      if (is32) then
        call rm_gram_point(int(a(1), c_int32_t), r32(1), st, detail)
        r = real(r32, c_double)
      else
        call rm_gram_point(int(a(1), c_int32_t), r(1), st, detail)
      end if
    end select
  end subroutine evaluate

  subroutine replay(file, layout, is32)
    character(len=*), intent(in) :: file
    integer, intent(in) :: layout
    logical, intent(in) :: is32
    character(len=65536) :: line, f(8)
    character(len=128) :: v(6), parts(128)
    character(len=64) :: name, err
    real(c_double) :: a(4), want(2), got(2), bound, eps
    integer :: unit, ios, st, id, j, k, start, finish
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
        if (name /= 'fermi_dirac_half' .and. name /= 'fermi_dirac_minus_half' .and. &
            name /= 'fermi_dirac_three_halves') cycle
        a(1) = num(f(3)); want(1) = num(f(5)); err = f(4)
        bound = num(f(6)) * max(abs(want(1)), tiny(1.0_c_double))
      case (2)
        if (index(name, 'lambert_w') /= 1) cycle
        if (index(name, '_u') > 0) cycle
        a(1) = num(f(2)); err = f(3); want(1) = num(f(4))
        bound = num(f(7)) * eps * num(f(6))
      case (3)
        if (index(name, 'fresnel') /= 1) cycle
        a(1) = num(f(2))
        call split(trim(f(3)), ',', v)
        want(1) = num(v(1))
        if (name == 'fresnel') want(2) = num(v(2))
        bound = 1.0e-15_c_double * maxval(abs(want))
        if (f(4) == 'z') bound = bound + 2.0e-16_c_double
        bound = bound + 1.0e-300_c_double
      case (4)
        if (name /= 'hardy_z' .and. name /= 'gram_point' .and. name /= 'hurwitz_zeta_complex') cycle
        do j = 1, 3
          a(j) = num(f(j+1))
        end do
        want = [num(f(6)), num(f(7))]
        bound = 1.0e-8_c_double * max(1.0_c_double, maxval(abs(want)))
      case (5)
        k = len_trim(name)
        if (k > 2) then
          if (name(k-1:k) == '_u') then
            if (.not. is32) call measured_row(name(:k-2), f, line)
            cycle
          end if
        end if
        if (name /= 'hyp1f1' .and. name /= 'hyperu' .and. name /= 'lambert_w0' .and. &
            name /= 'lambert_wm1' .and. name /= 'fresnel_c' .and. name /= 'fresnel_s') cycle
        call split(trim(f(2)), '|', v)
        do j = 1, 3
          if (len_trim(v(j)) > 0) a(j) = num(v(j))
        end do
        want(1) = num(f(3)); bound = 128 * eps * max(1.0_c_double, abs(want(1)))
      case (6)
        if (name /= 'hyp1f1' .and. name /= 'hyp1f1_regularized' .and. name /= 'hyperu') cycle
        start = 1
        do while (start <= len_trim(f(2)))
          finish = index(f(2)(start:), ';')
          if (finish == 0) finish = len_trim(f(2)) - start + 2
          call split(f(2)(start:start+finish-2), ',', v)
          start = start + finish
          do j = 1, 3
            a(j) = num(v(j))
          end do
          ! Replay moderate parameters, including regularized denominator poles.
          if (maxval(abs(a)) > 5 .or. abs(a(3)) < 0.01_c_double) cycle
          want(1) = num(v(4))
          call evaluate(trim(name), a, .false., got, st, id, detail)
          seen(id) = seen(id) + 1; checked = checked + 1
          if (st /= 0) then
            call check(rm_error_kind(st) == rm_no_value .and. &
                       index(rm_detail_reason(detail), 'not supported') == 1, 'documented unsupported status')
            call check((name == 'hyperu' .and. unsupported_u(a)) .or. abs(want(1)) < 1.0e-12_c_double, &
                       trim(name)//' documented unsupported region')
            cycle
          end if
          bound = 1.0e-13_c_double * max(1.0_c_double, abs(want(1)))
          call check(abs(got(1)-want(1)) <= bound, trim(name)//' packed value')
        end do
        cycle
      case (7)
        if (name /= 'hyp2f1' .and. name /= 'hyp2f1_regularized') cycle
        do j = 1, 4
          a(j) = num(f(j+1))
        end do
        if (maxval(abs(a(:3))) > 5) cycle
        want(1) = num(f(6))
        bound = 1.0e-8_c_double * max(1.0_c_double, abs(want(1)))
      end select
      call evaluate(trim(name), a, is32, got, st, id)
      if (id == 0) then
        print '(a)', 'unhandled reference name: '//trim(name)
        stop 2
      end if
      seen(id) = seen(id) + 1; checked = checked + 1
      if (err /= '-') then
        call check(st /= 0, trim(name)//' expected error')
      else
        call check(st == 0, trim(line)//' status')
        call check(maxval(abs(got-want)) <= bound, trim(line)//' value')
      end if
    end do
    close (unit)
  end subroutine replay

  ! Same supported-region contract as tests/hyperu.rs; unsupported rows must return NoValue.
  logical function unsupported_u(a)
    real(c_double), intent(in) :: a(4)
    real(c_double) :: c
    c = a(1) - a(2) + 1
    if ((a(1) <= 0 .and. a(1) == anint(a(1))) .or. (c <= 0 .and. c == anint(c))) then
      unsupported_u = .false.
    else
      unsupported_u = abs(a(2)-anint(a(2))) < 0.05_c_double .or. &
                      a(3) >= 1 .or. (a(1) > 1 .and. a(3) > 0.01_c_double)
    end if
  end function unsupported_u

  subroutine measured_row(name, f, line)
    character(len=*), intent(in) :: name, f(:), line
    character(len=128) :: v(3), d(3)
    type(measured) :: m(3)
    type(measured_result) :: r
    type(rm_error_detail) :: detail
    real(c_double) :: derivative, sd
    integer :: i, st, id, n
    if (name /= 'fresnel_c' .and. name /= 'fresnel_s' .and. name /= 'hyp1f1' .and. &
        name /= 'hyperu' .and. name /= 'lambert_w0' .and. name /= 'lambert_wm1') return
    call split(trim(f(2)), '|', v)
    call split(trim(f(4)), '|', d)
    n = merge(3, 1, name == 'hyp1f1' .or. name == 'hyperu')
    sd = 0.001_c_double
    do i = 1, n
      m(i) = measured(num(v(i)), 0.0_c_double)
    end do
    m(n)%std_dev = sd
    derivative = num(d(n))
    select case (name)
    case ('fresnel_c'); id = 1; call rm_fresnel_c(m(1), r, st, detail=detail)
    case ('fresnel_s'); id = 2; call rm_fresnel_s(m(1), r, st, detail=detail)
    case ('hyp1f1'); id = 3; call rm_hyp1f1(m(1), m(2), m(3), r, st, detail)
    case ('hyperu'); id = 4; call rm_hyperu(m(1), m(2), m(3), r, st, detail)
    case ('lambert_w0'); id = 5; call rm_lambert_w0(m(1), r, st, detail)
    case ('lambert_wm1'); id = 6; call rm_lambert_wm1(m(1), r, st, detail)
    end select
    useen(id) = useen(id) + 1; checked = checked + 1
    call check(st == 0, trim(line)//' measured status')
    call check(abs(r%value-num(f(3))) <= 1.0e-12_c_double * max(1.0_c_double, abs(r%value)), 'measured value')
    call check(abs(r%std_dev-abs(derivative)*sd) <= 1.0e-11_c_double * sd, 'measured deviation')
    if (id <= 2) call check(abs(r%gradient(1)-derivative) <= 1.0e-12_c_double, 'propagation gradient')
    if (id >= 3) call check(r%n_inputs == 0, 'direct C measured call has no gradient array')
  end subroutine measured_row

  ! Given registry IDs and invalid inputs, when called, then names round trip and errors stay local.
  subroutine registry_and_errors()
    integer :: st, i, count
    character(len=128) :: name
    character(len=1) :: short
    real(c_double) :: r
    type(measured_result) :: mr
    type(rm_error_detail) :: detail
    count = rm_function_count()
    call check(count > 0, 'registry count is positive')
    do i = 0, count - 1
      call rm_function_name(int(i, c_int32_t), name, st)
      call check(st == 0 .and. len_trim(name) > 0, 'registry valid ID has name')
    end do
    call rm_function_name(-1_c_int32_t, name, st)
    call check(st /= 0 .and. name == '', 'registry invalid ID')
    call rm_function_name(0_c_int32_t, short, st)
    call check(st /= 0 .and. short == '', 'registry insufficient buffer')
    call rm_hyp1f1(1.0_c_double, 0.0_c_double, 1.0_c_double, r, st, detail)
    call check(st /= 0, 'hyp1f1 denominator pole')
    call rm_gram_point(-2_c_int32_t, r, st)
    call check(st /= 0, 'negative Gram index')
    call rm_fresnel_c(ieee_value(r, ieee_quiet_nan), r, st, detail)
    call check(st /= 0 .and. rm_detail_field(detail) == 'x', 'Fresnel NaN detail')
    call rm_lambert_w0(measured(0.5_c_double, -1.0_c_double), mr, st, detail)
    call check(st /= 0, 'direct measured invalid deviation')
    call rm_hyperu(measured(0.5_c_double, 0.1_c_double), measured(1.5_c_double, 0.0_c_double), &
                   measured(0.75_c_double, 0.01_c_double), mr, st, detail)
    call check(st /= 0, 'hyperu uncertain parameter unavailable')
  end subroutine registry_and_errors
end program special_gaps_2
