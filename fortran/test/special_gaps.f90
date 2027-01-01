! Given repository oracle rows, when the additional special functions run, then
! nominal values, complex pairs, metadata and measured gradients agree.
program special_gaps
  use, intrinsic :: iso_c_binding
  use ricemath_special
  implicit none
  character(len=1024) :: dir
  integer :: failures = 0, checked = 0
  integer :: seen(15) = 0, measured_seen(7) = 0
  call get_environment_variable('RICEMATH_SPECIAL_DATA', dir)
  if (len_trim(dir) == 0) dir = '../tests/data'
  call replay('faddeeva/faddeeva.tsv', 1, .false.)
  call replay('faddeeva/faddeeva_f32.tsv', 1, .true.)
  call replay('zeta_complex/dirichlet_characters.tsv', 2, .false.)
  call replay('zeta_complex/zeta_complex.tsv', 2, .false.)
  call replay('zeta_complex/dirichlet_characters.tsv', 2, .true.)
  call replay('zeta_complex/zeta_complex.tsv', 2, .true.)
  call replay('fresnel_trig/fresnel_trig.tsv', 3, .false.)
  call replay('polylog/polylog.tsv', 4, .false.)
  call replay('uncertain_reference_newer.tsv', 5, .false.)
  call replay('uncertain_reference_newer.tsv', 5, .true.)
  call check(all(seen > 0), 'every nominal function has replay rows')
  call check(all(measured_seen > 0), 'every measured overload has replay rows')
  call errors()
  if (failures /= 0) stop 1
  print '(a,i0,a)', 'special_gaps: ok, ', checked, ' rows'
contains
  subroutine check(ok, label)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: label
    if (.not. ok) then
      failures = failures + 1
      if (failures <= 20) print '(a)', 'special_gaps: FAILED: '//label
    end if
  end subroutine check

  subroutine split(line, delimiter, fields)
    character(len=*), intent(in) :: line, delimiter
    character(len=*), intent(out) :: fields(:)
    integer :: i, first, n
    fields = ''; first = 1; n = 1
    do i = 1, len_trim(line)
      if (line(i:i) /= delimiter) cycle
      if (n > size(fields)) stop 2
      fields(n) = line(first:i-1)
      n = n + 1; first = i + 1
    end do
    if (n > size(fields)) stop 2
    fields(n) = line(first:len_trim(line))
  end subroutine split

  real(c_double) function num(text)
    character(len=*), intent(in) :: text
    integer :: ios
    num = 0
    if (text == '-') return
    read (text, *, iostat=ios) num
    if (ios /= 0) stop 2
  end function num

  subroutine replay(file, layout, is32)
    character(len=*), intent(in) :: file
    integer, intent(in) :: layout
    logical, intent(in) :: is32
    character(len=2048) :: line
    character(len=128) :: f(10), values(3)
    character(len=64) :: name, err
    real(c_double) :: a(4), want(2), got(2), bound, scale, eps
    integer(c_int32_t) :: props(4)
    integer :: unit, ios, st, id, i, k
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
        if (name /= 'faddeeva_w' .and. name /= 'erf_complex' .and. &
            name /= 'erfc_complex' .and. name /= 'erfi_complex') cycle
        a(1) = num(f(2)); a(2) = num(f(3)); err = f(5)
        want = [num(f(6)), num(f(7))]
        bound = num(f(9)) * eps * num(f(8))
      case (2)
        if (name /= 'dirichlet_l' .and. name /= 'dirichlet_value' .and. name /= 'dirichlet_props') cycle
        do i = 1, 4
          a(i) = num(f(i+1))
        end do
        want = [num(f(6)), num(f(7))]
        if (name == 'dirichlet_props') then
          call rm_dirichlet_character_info(int(a(1), c_int32_t), int(a(2), c_int32_t), props, st)
          call check(st == 0, trim(line)//' status')
          call check(all(props == int([want(2), want(1), a(3), a(4)], c_int32_t)), trim(line)//' metadata')
          seen(7) = seen(7) + 1; checked = checked + 1
          cycle
        end if
        bound = merge(1.0e-9_c_double, 1.0e-14_c_double, name == 'dirichlet_l')
        if (is32) bound = 128 * eps
        bound = bound * max(1.0_c_double, norm2(want))
      case (3)
        if (name /= 'cos_integral' .and. name /= 'cos_integral_cin' .and. name /= 'cosh_integral') cycle
        a(1) = num(f(2)); want(1) = num(f(3))
        bound = 1.0e-15_c_double * abs(want(1))
        if (f(4) == 'z') bound = bound + 2.0e-16_c_double
        if (abs(want(1)) < tiny(1.0_c_double)) bound = bound + 1.0e-300_c_double
      case (4)
        if (name /= 'fermi_dirac' .and. name /= 'bose_einstein') cycle
        a(1) = num(f(2)); a(2) = num(f(3)); err = f(4)
        want(1) = num(f(5)); bound = num(f(6)) * abs(want(1))
        if (want(1) == 0) bound = num(f(6))
      case (5)
        k = len_trim(name)
        if (k > 10) then
          if (name(k-9:k) == '_propagate') then
            if (.not. is32) call measured_row(name(:k-10), f, line)
            cycle
          end if
        end if
        if (name /= 'expint_ei' .and. name /= 'expint_ei_scaled' .and. name /= 'expint_ein' .and. &
            name /= 'cos_integral' .and. name /= 'cosh_integral' .and. &
            name /= 'fermi_dirac' .and. name /= 'bose_einstein') cycle
        call split(trim(f(2)), '|', values)
        a(1) = num(values(1))
        if (len_trim(values(2)) > 0) a(2) = num(values(2))
        want(1) = num(f(3))
        bound = 1.0e-12_c_double * abs(want(1))
        if (is32) bound = 128 * eps * abs(want(1))
      end select
      call evaluate(trim(name), a, is32, got, st, id)
      if (id == 0) stop 2
      seen(id) = seen(id) + 1; checked = checked + 1
      if (err /= '-' .and. .not. (err == 'NS-OK' .and. st == 0)) then
        call check(st /= 0, trim(line)//' error status')
      else
        call check(st == 0, trim(line)//' status')
        scale = norm2(got - want)
        call check(scale <= bound, trim(line)//' value')
      end if
    end do
    close (unit)
  end subroutine replay

  subroutine evaluate(name, a, is32, r, st, id)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: a(4)
    logical, intent(in) :: is32
    real(c_double), intent(out) :: r(2)
    integer, intent(out) :: st, id
    real(c_float) :: r32(2)
    r = 0; r32 = 0; id = 0; st = -1
    select case (name)
    case ('faddeeva_w')
      id = 1
      if (is32) then
        call rm_faddeeva_w(real(a(1), c_float), real(a(2), c_float), r32, st)
        r = real(r32, c_double)
      else
        call rm_faddeeva_w(a(1), a(2), r, st)
      end if
    case ('erf_complex')
      id = 2
      if (is32) then
        call rm_erf_complex(real(a(1), c_float), real(a(2), c_float), r32, st)
        r = real(r32, c_double)
      else
        call rm_erf_complex(a(1), a(2), r, st)
      end if
    case ('erfc_complex')
      id = 3
      if (is32) then
        call rm_erfc_complex(real(a(1), c_float), real(a(2), c_float), r32, st)
        r = real(r32, c_double)
      else
        call rm_erfc_complex(a(1), a(2), r, st)
      end if
    case ('erfi_complex')
      id = 4
      if (is32) then
        call rm_erfi_complex(real(a(1), c_float), real(a(2), c_float), r32, st)
        r = real(r32, c_double)
      else
        call rm_erfi_complex(a(1), a(2), r, st)
      end if
    case ('dirichlet_l')
      id = 5
      if (is32) then
        call rm_dirichlet_l(real(a(3), c_float), real(a(4), c_float), int(a(1), c_int32_t), int(a(2), c_int32_t), r32, st)
        r = real(r32, c_double)
      else
        call rm_dirichlet_l(a(3), a(4), int(a(1), c_int32_t), int(a(2), c_int32_t), r, st)
      end if
    case ('dirichlet_value')
      id = 6
      if (is32) then
        call rm_dirichlet_character_value(int(a(1), c_int32_t), int(a(2), c_int32_t), int(a(3), c_int32_t), r32, st)
        r = real(r32, c_double)
      else
        call rm_dirichlet_character_value(int(a(1), c_int32_t), int(a(2), c_int32_t), int(a(3), c_int32_t), r, st)
      end if
    case ('cos_integral')
      id = 8
      if (is32) then
        call rm_cos_integral(real(a(1), c_float), r32(1), st)
        r = real(r32, c_double)
      else
        call rm_cos_integral(a(1), r(1), st)
      end if
    case ('cos_integral_cin')
      id = 9
      if (is32) then
        call rm_cos_integral_cin(real(a(1), c_float), r32(1), st)
        r = real(r32, c_double)
      else
        call rm_cos_integral_cin(a(1), r(1), st)
      end if
    case ('cosh_integral')
      id = 10
      if (is32) then
        call rm_cosh_integral(real(a(1), c_float), r32(1), st)
        r = real(r32, c_double)
      else
        call rm_cosh_integral(a(1), r(1), st)
      end if
    case ('fermi_dirac')
      id = 11
      if (is32) then
        call rm_fermi_dirac(real(a(1), c_float), real(a(2), c_float), r32(1), st)
        r = real(r32, c_double)
      else
        call rm_fermi_dirac(a(1), a(2), r(1), st)
      end if
    case ('bose_einstein')
      id = 12
      if (is32) then
        call rm_bose_einstein(real(a(1), c_float), real(a(2), c_float), r32(1), st)
        r = real(r32, c_double)
      else
        call rm_bose_einstein(a(1), a(2), r(1), st)
      end if
    case ('expint_ei')
      id = 13
      if (is32) then
        call rm_expint_ei(real(a(1), c_float), r32(1), st)
        r = real(r32, c_double)
      else
        call rm_expint_ei(a(1), r(1), st)
      end if
    case ('expint_ei_scaled')
      id = 14
      if (is32) then
        call rm_expint_ei_scaled(real(a(1), c_float), r32(1), st)
        r = real(r32, c_double)
      else
        call rm_expint_ei_scaled(a(1), r(1), st)
      end if
    case ('expint_ein')
      id = 15
      if (is32) then
        call rm_expint_ein(real(a(1), c_float), r32(1), st)
        r = real(r32, c_double)
      else
        call rm_expint_ein(a(1), r(1), st)
      end if
    end select
  end subroutine evaluate

  ! Given measured reference inputs, when the overload runs, then nominal bits,
  ! derivatives, propagated spread and the optional correlation matrix are preserved.
  subroutine measured_row(name, f, line)
    character(len=*), intent(in) :: name, f(:), line
    character(len=128) :: x(3), d(3)
    type(measured) :: m(2)
    type(measured_result) :: res, correlated
    real(c_double) :: a(4), plain(2), variance, corr(2,2)
    integer :: i, n, st, st2, id, which
    if (name /= 'cos_integral' .and. name /= 'cosh_integral' .and. name /= 'expint_ei' .and. &
        name /= 'expint_ei_scaled' .and. name /= 'expint_ein' .and. &
        name /= 'fermi_dirac' .and. name /= 'bose_einstein') return
    call split(trim(f(2)), '|', x); call split(trim(f(4)), '|', d)
    n = merge(2, 1, name == 'fermi_dirac' .or. name == 'bose_einstein')
    a = 0
    do i = 1, n
      a(i) = num(x(i)); m(i) = measured(a(i), 0.01_c_double)
    end do
    if (n == 2) m(1)%std_dev = 0 ! The C API requires an exact integral order.
    call evaluate(name, a, .false., plain, st2, id)
    corr = 0; corr(1,1) = 1; corr(2,2) = 1
    select case (name)
    case ('cos_integral')
      which = 1
      call rm_cos_integral(m(1), res, st)
      call rm_cos_integral(m(1), correlated, st2, correlation=corr(:n,:n))
    case ('cosh_integral')
      which = 2
      call rm_cosh_integral(m(1), res, st)
      call rm_cosh_integral(m(1), correlated, st2, correlation=corr(:n,:n))
    case ('expint_ei')
      which = 3
      call rm_expint_ei(m(1), res, st)
      call rm_expint_ei(m(1), correlated, st2, correlation=corr(:n,:n))
    case ('expint_ei_scaled')
      which = 4
      call rm_expint_ei_scaled(m(1), res, st)
      call rm_expint_ei_scaled(m(1), correlated, st2, correlation=corr(:n,:n))
    case ('expint_ein')
      which = 5
      call rm_expint_ein(m(1), res, st)
      call rm_expint_ein(m(1), correlated, st2, correlation=corr(:n,:n))
    case ('fermi_dirac')
      which = 6
      call rm_fermi_dirac(m(1), m(2), res, st)
      call rm_fermi_dirac(m(1), m(2), correlated, st2, correlation=corr(:n,:n))
    case ('bose_einstein')
      which = 7
      call rm_bose_einstein(m(1), m(2), res, st)
      call rm_bose_einstein(m(1), m(2), correlated, st2, correlation=corr(:n,:n))
    end select
    measured_seen(which) = measured_seen(which) + 1
    call check(st == 0 .and. st2 == 0, trim(line)//' measured status')
    call check(transfer(res%value, 0_c_int64_t) == transfer(plain(1), 0_c_int64_t), trim(name)//' nominal bits')
    call check(abs(res%value - num(f(3))) <= 1.0e-12_c_double * abs(num(f(3))), trim(name)//' measured value')
    call check(res%n_inputs == n, trim(name)//' gradient length')
    do i = 1, n
      if (d(i) == '-') cycle
      call check(abs(res%gradient(i) - num(d(i))) <= 1.0e-6_c_double * abs(num(d(i))) + &
                 1.0e-12_c_double, trim(name)//' gradient')
    end do
    variance = 0
    do i = 1, n
      if (m(i)%std_dev > 0) variance = variance + (res%gradient(i) * m(i)%std_dev)**2
    end do
    call check(abs(res%std_dev - sqrt(variance)) <= 1.0e-12_c_double * sqrt(variance), trim(name)//' spread')
    call check(res%std_dev == correlated%std_dev, trim(name)//' identity correlation')
  end subroutine measured_row

  ! Given invalid nominal or measured arguments, when called with detail, then errors identify the field.
  subroutine errors()
    type(rm_error_detail) :: det
    type(measured_result) :: res
    real(c_double) :: r(2)
    integer(c_int32_t) :: props(4)
    integer :: st
    call rm_cos_integral(0.0_c_double, r(1), st, det)
    call check(rm_error_kind(st) == rm_invalid_input, 'Ci excludes zero')
    call rm_dirichlet_character_info(0_c_int32_t, 1_c_int32_t, props, st, det)
    call check(st /= 0 .and. rm_detail_field(det) == 'q', 'character invalid q detail')
    call rm_dirichlet_l(2.0_c_double, 0.0_c_double, 0_c_int32_t, 1_c_int32_t, r, st)
    call check(st /= 0, 'L invalid q')
    call rm_expint_ei(measured(1.0_c_double, -1.0_c_double), res, st, detail=det)
    call check(st /= 0 .and. rm_detail_field(det) == 'std_dev', 'invalid measured spread')
    call rm_fermi_dirac(measured(0.5_c_double, 0.0_c_double), measured(0.3_c_double, 0.0_c_double), res, st)
    call check(st == 0 .and. res%std_dev == 0, 'exact measured inputs')
    call rm_fermi_dirac(measured(0.5_c_double, 0.01_c_double), measured(0.3_c_double, 0.01_c_double), res, st)
    call check(st == rm_unavailable, 'uncertain Fermi order is unavailable')
    call rm_bose_einstein(measured(0.5_c_double, 0.01_c_double), measured(-0.3_c_double, 0.01_c_double), res, st)
    call check(st == rm_unavailable, 'uncertain Bose order is unavailable')
  end subroutine errors
end program special_gaps
