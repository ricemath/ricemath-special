! Replays the cases of the repository results file through the Fortran module.
! The path is the first argument or the variable RICEMATH_SPECIAL_RESULTS.
program replay
  use, intrinsic :: iso_c_binding
  use, intrinsic :: iso_fortran_env, only: int64
  use ricemath_special
  implicit none
  character(len=1024) :: path, line
  character(len=64) :: name, prec
  character(len=32) :: fld
  integer :: unit, ios, nrows, nfail, nend, tabs(8), nt, i, status, expect_status
  real(c_double) :: a(4), r64
  real(c_float) :: r32
  integer(int64) :: expect_bits, got_bits
  type(rm_error_detail) :: det
  logical :: is32, known

  call get_command_argument(1, path)
  if (len_trim(path) == 0) call get_environment_variable('RICEMATH_SPECIAL_RESULTS', path)
  if (len_trim(path) == 0) then
    print '(a)', 'replay: set RICEMATH_SPECIAL_RESULTS to the results file'
    stop 2
  end if
  open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
  if (ios /= 0) then
    print '(a)', 'replay: cannot open the results file'
    stop 2
  end if
  nrows = 0
  nfail = 0
  nend = -1
  do
    read (unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:4) == 'END ') then
      read (line(5:), *) nend
      cycle
    end if
    nt = 0
    tabs = 0
    do i = 1, len_trim(line)
      if (line(i:i) == achar(9)) then
        nt = nt + 1
        if (nt <= 8) tabs(nt) = i
      end if
    end do
    if (nt /= 7) then
      print '(a)', 'replay: bad record: '//trim(line)
      nfail = nfail + 1
      cycle
    end if
    prec = line(tabs(1) + 1:tabs(2) - 1)
    name = line(tabs(2) + 1:tabs(3) - 1)
    call parse_inputs(line(tabs(4) + 1:tabs(5) - 1), a)
    read (line(tabs(5) + 1:tabs(6) - 1), *) expect_status
    expect_bits = hex_bits(line(tabs(6) + 1:tabs(7) - 1))
    fld = line(tabs(7) + 1:)
    is32 = trim(prec) == 'f32'
    r64 = 0
    r32 = 0
    det%field = c_null_char
    known = .true.
    status = 0
    select case (trim(name))

    case ('gamma')
      if (is32) then
        call rm_gamma(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_gamma(a(1), r64, status, det)
      end if
    case ('ln_gamma')
      if (is32) then
        call rm_ln_gamma(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_ln_gamma(a(1), r64, status, det)
      end if
    case ('gamma_sign')
      if (is32) then
        call rm_gamma_sign(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_gamma_sign(a(1), r64, status, det)
      end if
    case ('digamma')
      if (is32) then
        call rm_digamma(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_digamma(a(1), r64, status, det)
      end if
    case ('trigamma')
      if (is32) then
        call rm_trigamma(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_trigamma(a(1), r64, status, det)
      end if
    case ('erf')
      if (is32) then
        call rm_erf(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_erf(a(1), r64, status, det)
      end if
    case ('erfc')
      if (is32) then
        call rm_erfc(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_erfc(a(1), r64, status, det)
      end if
    case ('erfcx')
      if (is32) then
        call rm_erfcx(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_erfcx(a(1), r64, status, det)
      end if
    case ('dawson')
      if (is32) then
        call rm_dawson(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_dawson(a(1), r64, status, det)
      end if
    case ('erf_inv')
      if (is32) then
        call rm_erf_inv(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_erf_inv(a(1), r64, status, det)
      end if
    case ('erfc_inv')
      if (is32) then
        call rm_erfc_inv(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_erfc_inv(a(1), r64, status, det)
      end if
    case ('beta')
      if (is32) then
        call rm_beta(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_beta(a(1), a(2), r64, status, det)
      end if
    case ('ln_beta')
      if (is32) then
        call rm_ln_beta(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_ln_beta(a(1), a(2), r64, status, det)
      end if
    case ('gamma_ratio')
      if (is32) then
        call rm_gamma_ratio(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_gamma_ratio(a(1), a(2), r64, status, det)
      end if
    case ('pochhammer')
      if (is32) then
        call rm_pochhammer(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_pochhammer(a(1), a(2), r64, status, det)
      end if
    case ('gamma_p')
      if (is32) then
        call rm_gamma_p(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_gamma_p(a(1), a(2), r64, status, det)
      end if
    case ('gamma_q')
      if (is32) then
        call rm_gamma_q(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_gamma_q(a(1), a(2), r64, status, det)
      end if
    case ('gamma_p_inv')
      if (is32) then
        call rm_gamma_p_inv(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_gamma_p_inv(a(1), a(2), r64, status, det)
      end if
    case ('gamma_q_inv')
      if (is32) then
        call rm_gamma_q_inv(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_gamma_q_inv(a(1), a(2), r64, status, det)
      end if
    case ('beta_inc')
      if (is32) then
        call rm_beta_inc(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_beta_inc(a(1), a(2), a(3), r64, status, det)
      end if
    case ('beta_inc_inv')
      if (is32) then
        call rm_beta_inc_inv(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_beta_inc_inv(a(1), a(2), a(3), r64, status, det)
      end if
    case ('erfi')
      if (is32) then
        call rm_erfi(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_erfi(a(1), r64, status, det)
      end if
    case ('ln_erfc')
      if (is32) then
        call rm_ln_erfc(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_ln_erfc(a(1), r64, status, det)
      end if
    case ('normal_cdf')
      if (is32) then
        call rm_normal_cdf(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_normal_cdf(a(1), r64, status, det)
      end if
    case ('ln_normal_cdf')
      if (is32) then
        call rm_ln_normal_cdf(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_ln_normal_cdf(a(1), r64, status, det)
      end if
    case ('normal_quantile')
      if (is32) then
        call rm_normal_quantile(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_normal_quantile(a(1), r64, status, det)
      end if
    case ('normal_quantile_upper')
      if (is32) then
        call rm_normal_quantile_upper(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_normal_quantile_upper(a(1), r64, status, det)
      end if
    case ('ln_normal_quantile')
      if (is32) then
        call rm_ln_normal_quantile(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_ln_normal_quantile(a(1), r64, status, det)
      end if
    case ('binomial')
      if (is32) then
        call rm_binomial(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_binomial(a(1), a(2), r64, status, det)
      end if
    case ('ln_binomial')
      if (is32) then
        call rm_ln_binomial(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_ln_binomial(a(1), a(2), r64, status, det)
      end if
    case ('ln_pochhammer')
      if (is32) then
        call rm_ln_pochhammer(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_ln_pochhammer(a(1), a(2), r64, status, det)
      end if
    case ('beta_inc_c')
      if (is32) then
        call rm_beta_inc_c(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_beta_inc_c(a(1), a(2), a(3), r64, status, det)
      end if
    case ('student_t_cdf')
      if (is32) then
        call rm_student_t_cdf(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_student_t_cdf(a(1), a(2), r64, status, det)
      end if
    case ('f_cdf')
      if (is32) then
        call rm_f_cdf(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_f_cdf(a(1), a(2), a(3), r64, status, det)
      end if
    case ('f_sf')
      if (is32) then
        call rm_f_sf(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_f_sf(a(1), a(2), a(3), r64, status, det)
      end if
    case ('binomial_cdf')
      if (is32) then
        call rm_binomial_cdf(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_binomial_cdf(a(1), a(2), a(3), r64, status, det)
      end if
    case ('chi2_cdf')
      if (is32) then
        call rm_chi2_cdf(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_chi2_cdf(a(1), a(2), r64, status, det)
      end if
    case ('chi2_sf')
      if (is32) then
        call rm_chi2_sf(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_chi2_sf(a(1), a(2), r64, status, det)
      end if
    case ('chi_square_quantile')
      if (is32) then
        call rm_chi_square_quantile(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_chi_square_quantile(a(1), a(2), r64, status, det)
      end if
    case ('chi_square_quantile_upper')
      if (is32) then
        call rm_chi_square_quantile_upper(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_chi_square_quantile_upper(a(1), a(2), r64, status, det)
      end if
    case ('poisson_cdf')
      if (is32) then
        call rm_poisson_cdf(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_poisson_cdf(a(1), a(2), r64, status, det)
      end if
    case ('poisson_sf')
      if (is32) then
        call rm_poisson_sf(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_poisson_sf(a(1), a(2), r64, status, det)
      end if
    case ('student_t_sf')
      if (is32) then
        call rm_student_t_sf(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_student_t_sf(a(1), a(2), r64, status, det)
      end if
    case ('student_t_ppf')
      if (is32) then
        call rm_student_t_ppf(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_student_t_ppf(a(1), a(2), r64, status, det)
      end if
    case ('student_t_two_sided_quantile')
      if (is32) then
        call rm_student_t_two_sided_quantile(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_student_t_two_sided_quantile(a(1), a(2), r64, status, det)
      end if
    case ('gamma_dist_cdf')
      if (is32) then
        call rm_gamma_dist_cdf(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_gamma_dist_cdf(a(1), a(2), a(3), r64, status, det)
      end if
    case ('gamma_dist_sf')
      if (is32) then
        call rm_gamma_dist_sf(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_gamma_dist_sf(a(1), a(2), a(3), r64, status, det)
      end if
    case ('gamma_dist_quantile')
      if (is32) then
        call rm_gamma_dist_quantile(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_gamma_dist_quantile(a(1), a(2), a(3), r64, status, det)
      end if
    case ('f_quantile')
      if (is32) then
        call rm_f_quantile(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_f_quantile(a(1), a(2), a(3), r64, status, det)
      end if
    case ('f_quantile_upper')
      if (is32) then
        call rm_f_quantile_upper(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_f_quantile_upper(a(1), a(2), a(3), r64, status, det)
      end if
    case ('binomial_sf')
      if (is32) then
        call rm_binomial_sf(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_binomial_sf(a(1), a(2), a(3), r64, status, det)
      end if
    case ('neg_binomial_cdf')
      if (is32) then
        call rm_neg_binomial_cdf(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_neg_binomial_cdf(a(1), a(2), a(3), r64, status, det)
      end if
    case ('expint_en')
      if (is32) then
        call rm_expint_en(int(a(1), c_int32_t), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_expint_en(int(a(1), c_int32_t), a(2), r64, status, det)
      end if
    case ('expint_e1')
      if (is32) then
        call rm_expint_e1(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_expint_e1(a(1), r64, status, det)
      end if
    case ('polygamma')
      if (is32) then
        call rm_polygamma(int(a(1), c_int32_t), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_polygamma(int(a(1), c_int32_t), a(2), r64, status, det)
      end if
    case ('hurwitz_zeta')
      if (is32) then
        call rm_hurwitz_zeta(real(a(1), c_float), real(a(2), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_hurwitz_zeta(a(1), a(2), r64, status, det)
      end if
    case ('zeta')
      if (is32) then
        call rm_zeta(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_zeta(a(1), r64, status, det)
      end if
    case ('zetac')
      if (is32) then
        call rm_zetac(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_zetac(a(1), r64, status, det)
      end if
    case ('dilog')
      if (is32) then
        call rm_dilog(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_dilog(a(1), r64, status, det)
      end if
    case ('dirichlet_eta')
      if (is32) then
        call rm_dirichlet_eta(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_dirichlet_eta(a(1), r64, status, det)
      end if
    case ('struve_h0')
      if (is32) then
        call rm_struve_h0(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_struve_h0(a(1), r64, status, det)
      end if
    case ('struve_h1')
      if (is32) then
        call rm_struve_h1(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_struve_h1(a(1), r64, status, det)
      end if
    case ('struve_l0')
      if (is32) then
        call rm_struve_l0(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_struve_l0(a(1), r64, status, det)
      end if
    case ('struve_l1')
      if (is32) then
        call rm_struve_l1(real(a(1), c_float), r32, status, det)
        r64 = real(r32, c_double)
      else
        call rm_struve_l1(a(1), r64, status, det)
      end if
    case default
      known = .false.
    end select
    nrows = nrows + 1
    if (.not. known) then
      nfail = nfail + 1
      print '(a)', 'replay: unknown function '//trim(name)
      cycle
    end if
    if (status /= expect_status) then
      nfail = nfail + 1
      print '(a,i0,a,i0)', 'replay: '//trim(name)//' status ', status, ' expected ', expect_status
      cycle
    end if
    if (status /= 0) then
      if (trim(fld) /= '-') then
        if (rm_detail_field(det) /= trim(fld)) then
          nfail = nfail + 1
          print '(a)', 'replay: '//trim(name)//' field '//rm_detail_field(det)//' expected '//trim(fld)
        end if
      end if
    else
      got_bits = transfer(r64, got_bits)
      if (got_bits /= expect_bits) then
        nfail = nfail + 1
        print '(a)', 'replay: '//trim(name)//' result bits differ'
      end if
    end if
  end do
  close (unit)
  if (nend < 0 .or. nend /= nrows) then
    print '(a,i0,a,i0)', 'replay: rows ', nrows, ' END ', nend
    stop 1
  end if
  print '(a,i0,a,i0,a)', 'replay: ', nrows, ' rows, ', nfail, ' differences'
  if (nfail /= 0) stop 1

contains

  function hex_bits(s) result(v)
    character(len=*), intent(in) :: s
    integer(int64) :: v
    integer :: k, d
    v = 0
    do k = 1, len_trim(s)
      d = index('0123456789abcdef', s(k:k)) - 1
      v = ior(ishft(v, 4), int(d, int64))
    end do
  end function hex_bits

  subroutine parse_inputs(s, vals)
    character(len=*), intent(in) :: s
    real(c_double), intent(out) :: vals(4)
    integer :: p, q, n
    vals = 0
    p = 1
    n = 0
    do
      q = index(s(p:), ',')
      n = n + 1
      if (q == 0) then
        vals(n) = transfer(hex_bits(s(p:)), vals(n))
        exit
      end if
      vals(n) = transfer(hex_bits(s(p:p + q - 2)), vals(n))
      p = p + q
    end do
  end subroutine parse_inputs

end program replay

