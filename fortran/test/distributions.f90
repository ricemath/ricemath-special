! Replay of tests/data/distributions/distributions.tsv through the Fortran interface, and one invalid input.
program distributions
  use, intrinsic :: iso_c_binding
  use ricemath_special
  implicit none
  character(len=2048) :: path, line
  character(len=64) :: cell(8)
  integer :: unit, ios, count, errors, failures, n, status
  real(c_double) :: a(3), r, want, e

  count = 0
  errors = 0
  failures = 0
  call get_environment_variable('RICEMATH_SPECIAL_DATA', path)
  if (len_trim(path) == 0) path = '../tests/data'
  open(newunit=unit, file=trim(path)//'/distributions/distributions.tsv', status='old', action='read', iostat=ios)
  call check(ios == 0, 'the reference file opens')
  if (ios /= 0) stop 1
  do
    read(unit, '(A)', iostat=ios) line
    if (ios /= 0) exit
    if (len_trim(line) == 0 .or. line(1:1) == '#' .or. line(1:8) == 'function') cycle
    call split(line, cell)
    a = 0.5_c_double
    n = 2
    if (index(cell(1), 'gamma_dist') == 1 .or. index(cell(1), 'f_quantile') == 1 .or. &
        index(cell(1), 'binomial') == 1 .or. index(cell(1), 'neg_binomial') == 1) n = 3
    if (trim(cell(2)) /= '-') read(cell(2), *) a(1)
    if (trim(cell(3)) /= '-') read(cell(3), *) a(2)
    if (trim(cell(4)) /= '-') read(cell(4), *) a(3)
    r = 0
    call run(trim(cell(1)), a, r, status)
    if (trim(cell(8)) /= '-') then
      call check(status /= 0, trim(cell(1))//' rejects the row')
      errors = errors + 1
      cycle
    end if
    read(cell(5), *) want
    read(cell(7), *) e
    if (want == 0.0_c_double) then
      call check(status == 0 .and. abs(r) <= e, trim(cell(1))//' within the tolerance')
    else
      call check(status == 0 .and. abs((r - want) / want) <= e, trim(cell(1))//' within the tolerance')
    end if
    count = count + 1
  end do
  close(unit)
  call check(count >= 1000, 'at least 1000 rows')
  call check(errors >= 1, 'at least one invalid row')

  ! Given a degrees of freedom that is not positive, when chi2_cdf runs, then the status is invalid_input.
  call rm_chi2_cdf(1.0_c_double, -1.0_c_double, r, status)
  call check(rm_error_kind(status) == rm_invalid_input, 'negative degrees of freedom is invalid_input')

  if (failures /= 0) then
    print '(A,I0)', 'distributions: failures: ', failures
    stop 1
  end if
  print '(A,I0,A)', 'distributions: ', count, ' rows pass'

contains

  subroutine split(text, cells)
    character(len=*), intent(in) :: text
    character(len=64), intent(out) :: cells(8)
    integer :: i, start, k
    cells = ''
    k = 1
    start = 1
    do i = 1, len_trim(text) + 1
      if (i > len_trim(text) .or. text(i:i) == achar(9)) then
        if (k <= 8) cells(k) = text(start:i - 1)
        k = k + 1
        start = i + 1
      end if
    end do
  end subroutine split

  subroutine run(name, a, r, status)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: a(3)
    real(c_double), intent(out) :: r
    integer, intent(out) :: status
    select case (name)
    case ('chi2_cdf')
      call rm_chi2_cdf(a(1), a(2), r, status)
    case ('chi2_sf')
      call rm_chi2_sf(a(1), a(2), r, status)
    case ('chi_square_quantile')
      call rm_chi_square_quantile(a(1), a(2), r, status)
    case ('chi_square_quantile_upper')
      call rm_chi_square_quantile_upper(a(1), a(2), r, status)
    case ('poisson_cdf')
      call rm_poisson_cdf(a(1), a(2), r, status)
    case ('poisson_sf')
      call rm_poisson_sf(a(1), a(2), r, status)
    case ('student_t_sf')
      call rm_student_t_sf(a(1), a(2), r, status)
    case ('student_t_ppf')
      call rm_student_t_ppf(a(1), a(2), r, status)
    case ('student_t_two_sided_quantile')
      call rm_student_t_two_sided_quantile(a(1), a(2), r, status)
    case ('gamma_dist_cdf')
      call rm_gamma_dist_cdf(a(1), a(2), a(3), r, status)
    case ('gamma_dist_sf')
      call rm_gamma_dist_sf(a(1), a(2), a(3), r, status)
    case ('gamma_dist_quantile')
      call rm_gamma_dist_quantile(a(1), a(2), a(3), r, status)
    case ('f_quantile')
      call rm_f_quantile(a(1), a(2), a(3), r, status)
    case ('f_quantile_upper')
      call rm_f_quantile_upper(a(1), a(2), a(3), r, status)
    case ('binomial_sf')
      call rm_binomial_sf(a(1), a(2), a(3), r, status)
    case ('neg_binomial_cdf')
      call rm_neg_binomial_cdf(a(1), a(2), a(3), r, status)
    case default
      r = 0
      status = -1
    end select
  end subroutine run

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(2A)', 'FAIL: ', what
    end if
  end subroutine check
end program distributions
