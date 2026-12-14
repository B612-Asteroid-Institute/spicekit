# Benchmark results

spicekit vs CSpice, side-by-side on matched inputs.

- Commit: `f6e1e500a3659a231a48005cb995ef49f4cba543`
- Runner: `Linux` (`x86_64`)
- Generated: 2026-12-14 19:15:32 UTC
- Source: `cargo run --release --bin spicekit-bench`

Speedup = cspice / spicekit (higher is better for spicekit).

| op | case | n | cspice p50 (µs) | spicekit p50 (µs) | speedup p50 | cspice p95 (µs) | spicekit p95 (µs) | speedup p95 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| spkez_batch | sun_wrt_ssb_j2000 | 1 | 0.84 | 0.13 | 6.47x | 1.32 | 0.18 | 7.30x |
| spkez_batch | sun_wrt_ssb_j2000 | 100 | 54.95 | 5.14 | 10.70x | 76.09 | 5.16 | 14.75x |
| spkez_batch | sun_wrt_ssb_j2000 | 1000 | 558.54 | 50.80 | 11.00x | 568.98 | 57.18 | 9.95x |
| spkez_batch | sun_wrt_ssb_j2000 | 10000 | 5589.03 | 514.66 | 10.86x | 5976.83 | 533.98 | 11.19x |
| spkez_batch | sun_wrt_ssb_ecliptic | 1 | 0.88 | 0.12 | 7.35x | 1.05 | 0.16 | 6.58x |
| spkez_batch | sun_wrt_ssb_ecliptic | 100 | 60.73 | 5.38 | 11.29x | 76.05 | 5.40 | 14.09x |
| spkez_batch | sun_wrt_ssb_ecliptic | 1000 | 592.08 | 53.14 | 11.14x | 605.76 | 60.23 | 10.06x |
| spkez_batch | sun_wrt_ssb_ecliptic | 10000 | 5942.75 | 539.48 | 11.02x | 6211.88 | 545.55 | 11.39x |
| spkez_batch | earth_wrt_sun_ecliptic | 1 | 2.14 | 0.34 | 6.30x | 5.30 | 0.45 | 11.77x |
| spkez_batch | earth_wrt_sun_ecliptic | 100 | 715.84 | 21.37 | 33.49x | 1363.77 | 28.50 | 47.85x |
| spkez_batch | earth_wrt_sun_ecliptic | 1000 | 2365.28 | 261.92 | 9.03x | 3145.15 | 359.97 | 8.74x |
| spkez_batch | earth_wrt_sun_ecliptic | 10000 | 18435.37 | 2121.90 | 8.69x | 21651.65 | 2182.57 | 9.92x |
| spkez_batch | moon_wrt_earth_j2000 | 1 | 3.10 | 0.27 | 11.42x | 3.81 | 0.29 | 13.12x |
| spkez_batch | moon_wrt_earth_j2000 | 100 | 1009.93 | 17.41 | 58.02x | 1021.48 | 17.45 | 58.55x |
| spkez_batch | moon_wrt_earth_j2000 | 1000 | 2850.29 | 167.75 | 16.99x | 2961.92 | 211.62 | 14.00x |
| spkez_batch | moon_wrt_earth_j2000 | 10000 | 20341.33 | 1688.50 | 12.05x | 20549.99 | 1749.89 | 11.74x |
| spkez_batch | moon_wrt_earth_itrf93 | 1 | 4.90 | 0.50 | 9.77x | 5.27 | 0.62 | 8.48x |
| spkez_batch | moon_wrt_earth_itrf93 | 100 | 1640.68 | 35.18 | 46.63x | 1791.15 | 35.52 | 50.42x |
| spkez_batch | moon_wrt_earth_itrf93 | 1000 | 6379.65 | 346.46 | 18.41x | 6477.92 | 357.18 | 18.14x |
| spkez_batch | moon_wrt_earth_itrf93 | 10000 | 35243.09 | 3482.97 | 10.12x | 35889.20 | 3886.72 | 9.23x |
| spkez_batch | mars_bc_wrt_sun_j2000 | 1 | 1.61 | 0.25 | 6.45x | 4.09 | 0.40 | 10.21x |
| spkez_batch | mars_bc_wrt_sun_j2000 | 100 | 116.56 | 14.96 | 7.79x | 191.19 | 32.34 | 5.91x |
| spkez_batch | mars_bc_wrt_sun_j2000 | 1000 | 1186.91 | 149.70 | 7.93x | 1202.25 | 209.29 | 5.74x |
| spkez_batch | mars_bc_wrt_sun_j2000 | 10000 | 11763.24 | 1506.59 | 7.81x | 11921.88 | 1661.87 | 7.17x |
| spkez_batch | saturn_bc_wrt_sun_j2000 | 1 | 1.55 | 0.22 | 7.06x | 4.19 | 0.28 | 14.95x |
| spkez_batch | saturn_bc_wrt_sun_j2000 | 100 | 109.98 | 13.91 | 7.91x | 127.92 | 21.00 | 6.09x |
| spkez_batch | saturn_bc_wrt_sun_j2000 | 1000 | 1117.13 | 139.10 | 8.03x | 1155.56 | 155.30 | 7.44x |
| spkez_batch | saturn_bc_wrt_sun_j2000 | 10000 | 11122.88 | 1403.73 | 7.92x | 11345.32 | 1669.05 | 6.80x |
| pxform_batch | ITRF93->J2000 | 1 | 1.27 | 0.25 | 5.07x | 1.60 | 13.00 | 0.12x |
| sxform_batch | ITRF93->J2000 | 1 | 1.39 | 0.21 | 6.60x | 2.35 | 0.25 | 9.41x |
| pxform_batch | ITRF93->J2000 | 100 | 594.12 | 17.95 | 33.11x | 606.83 | 103.66 | 5.85x |
| sxform_batch | ITRF93->J2000 | 100 | 604.12 | 17.14 | 35.26x | 614.56 | 17.56 | 35.01x |
| pxform_batch | ITRF93->J2000 | 1000 | 3614.62 | 179.01 | 20.19x | 3748.10 | 190.31 | 19.69x |
| sxform_batch | ITRF93->J2000 | 1000 | 3698.78 | 172.70 | 21.42x | 3820.86 | 181.43 | 21.06x |
| pxform_batch | ITRF93->J2000 | 10000 | 17444.59 | 1801.59 | 9.68x | 18262.89 | 1828.72 | 9.99x |
| sxform_batch | ITRF93->J2000 | 10000 | 18598.24 | 1735.53 | 10.72x | 19385.65 | 2201.01 | 8.81x |
| pxform_batch | J2000->ITRF93 | 1 | 1.40 | 0.22 | 6.37x | 1.63 | 0.25 | 6.51x |
| sxform_batch | J2000->ITRF93 | 1 | 1.58 | 0.25 | 6.30x | 1.69 | 2.08 | 0.81x |
| pxform_batch | J2000->ITRF93 | 100 | 605.66 | 17.86 | 33.92x | 611.88 | 18.30 | 33.44x |
| sxform_batch | J2000->ITRF93 | 100 | 626.14 | 17.25 | 36.31x | 632.73 | 25.13 | 25.18x |
| pxform_batch | J2000->ITRF93 | 1000 | 3612.05 | 180.50 | 20.01x | 3715.46 | 236.42 | 15.72x |
| sxform_batch | J2000->ITRF93 | 1000 | 3820.97 | 173.38 | 22.04x | 3892.58 | 182.27 | 21.36x |
| pxform_batch | J2000->ITRF93 | 10000 | 17179.01 | 1806.09 | 9.51x | 21222.78 | 2013.14 | 10.54x |
| sxform_batch | J2000->ITRF93 | 10000 | 18904.34 | 1733.64 | 10.90x | 19716.38 | 1785.21 | 11.04x |
| pxform_batch | ITRF93->ECLIPJ2000 | 1 | 2.13 | 0.27 | 7.90x | 4.04 | 0.29 | 13.92x |
| sxform_batch | ITRF93->ECLIPJ2000 | 1 | 2.92 | 0.21 | 13.92x | 3.38 | 0.24 | 14.05x |
| pxform_batch | ITRF93->ECLIPJ2000 | 100 | 606.50 | 18.01 | 33.68x | 616.54 | 18.46 | 33.40x |
| sxform_batch | ITRF93->ECLIPJ2000 | 100 | 629.88 | 17.11 | 36.80x | 641.49 | 17.20 | 37.30x |
| pxform_batch | ITRF93->ECLIPJ2000 | 1000 | 3777.97 | 180.16 | 20.97x | 3850.61 | 215.78 | 17.85x |
| sxform_batch | ITRF93->ECLIPJ2000 | 1000 | 4010.18 | 172.81 | 23.21x | 4423.07 | 191.75 | 23.07x |
| pxform_batch | ITRF93->ECLIPJ2000 | 10000 | 18922.94 | 1799.21 | 10.52x | 19756.05 | 1816.19 | 10.88x |
| sxform_batch | ITRF93->ECLIPJ2000 | 10000 | 21114.67 | 1724.19 | 12.25x | 21919.44 | 1794.61 | 12.21x |
| pxform_batch | ECLIPJ2000->ITRF93 | 1 | 2.85 | 0.28 | 10.19x | 4.64 | 0.29 | 15.99x |
| sxform_batch | ECLIPJ2000->ITRF93 | 1 | 1.91 | 0.21 | 9.06x | 3.67 | 0.25 | 14.64x |
| pxform_batch | ECLIPJ2000->ITRF93 | 100 | 612.08 | 17.95 | 34.11x | 638.91 | 18.39 | 34.75x |
| sxform_batch | ECLIPJ2000->ITRF93 | 100 | 634.30 | 17.32 | 36.63x | 640.47 | 25.02 | 25.60x |
| pxform_batch | ECLIPJ2000->ITRF93 | 1000 | 3819.23 | 180.09 | 21.21x | 3994.03 | 200.50 | 19.92x |
| sxform_batch | ECLIPJ2000->ITRF93 | 1000 | 4022.91 | 173.51 | 23.19x | 4138.11 | 185.06 | 22.36x |
| pxform_batch | ECLIPJ2000->ITRF93 | 10000 | 18975.78 | 1800.41 | 10.54x | 19827.14 | 1838.01 | 10.79x |
| sxform_batch | ECLIPJ2000->ITRF93 | 10000 | 21462.72 | 1732.42 | 12.39x | 22334.38 | 1800.24 | 12.41x |
| pool_sxform_batch | eop_1_file | 1 | 2.01 | 0.30 | 6.71x | 3.00 | 0.33 | 9.08x |
| pool_sxform_batch | eop_1_file | 100 | 170.99 | 24.94 | 6.86x | 187.72 | 25.31 | 7.42x |
| pool_sxform_batch | eop_1_file | 1000 | 1709.12 | 249.13 | 6.86x | 1802.18 | 259.08 | 6.96x |
| pool_sxform_batch | eop_1_file | 10000 | 16889.15 | 2491.70 | 6.78x | 17030.03 | 2502.63 | 6.80x |
| pool_sxform_batch | eop_2_files | 1 | 1.61 | 0.30 | 5.37x | 1.86 | 0.34 | 5.46x |
| pool_sxform_batch | eop_2_files | 100 | 167.05 | 25.16 | 6.64x | 236.45 | 38.08 | 6.21x |
| pool_sxform_batch | eop_2_files | 1000 | 1735.15 | 247.87 | 7.00x | 1754.77 | 261.04 | 6.72x |
| pool_sxform_batch | eop_2_files | 10000 | 17115.00 | 2482.04 | 6.90x | 21172.74 | 2500.62 | 8.47x |
| pool_sxform_batch | eop_3_files | 1 | 1.47 | 0.31 | 4.75x | 1.70 | 0.37 | 4.59x |
| pool_sxform_batch | eop_3_files | 100 | 153.65 | 24.95 | 6.16x | 171.99 | 36.61 | 4.70x |
| pool_sxform_batch | eop_3_files | 1000 | 1596.45 | 248.48 | 6.42x | 1628.68 | 255.90 | 6.36x |
| pool_sxform_batch | eop_3_files | 10000 | 15720.03 | 2492.86 | 6.31x | 17263.83 | 2760.25 | 6.25x |
| pool_sxform_batch | eop_3_files_straddle | 1 | 1.44 | 0.43 | 3.35x | 4.62 | 0.46 | 10.01x |
| pool_sxform_batch | eop_3_files_straddle | 100 | 721.72 | 25.78 | 28.00x | 732.16 | 27.99 | 26.16x |
| pool_sxform_batch | eop_3_files_straddle | 1000 | 6697.70 | 266.23 | 25.16x | 6828.45 | 281.15 | 24.29x |
| pool_sxform_batch | eop_3_files_straddle | 10000 | 42957.14 | 2684.07 | 16.00x | 43471.38 | 3255.39 | 13.35x |
| pool_spkez_batch | de440_x1 | 1 | 1.15 | 0.25 | 4.60x | 1.33 | 0.35 | 3.79x |
| pool_spkez_batch | de440_x1 | 100 | 591.82 | 21.10 | 28.05x | 650.12 | 28.30 | 22.97x |
| pool_spkez_batch | de440_x1 | 1000 | 1996.07 | 207.19 | 9.63x | 2027.72 | 213.84 | 9.48x |
| pool_spkez_batch | de440_x1 | 10000 | 15794.15 | 2076.56 | 7.61x | 15955.68 | 2155.46 | 7.40x |
| pool_spkez_batch | de440_x2 | 1 | 1.54 | 0.33 | 4.66x | 1.58 | 0.34 | 4.64x |
| pool_spkez_batch | de440_x2 | 100 | 553.48 | 21.11 | 26.22x | 570.32 | 21.30 | 26.77x |
| pool_spkez_batch | de440_x2 | 1000 | 1711.86 | 207.22 | 8.26x | 1834.41 | 214.95 | 8.53x |
| pool_spkez_batch | de440_x2 | 10000 | 12856.99 | 2074.83 | 6.20x | 13065.01 | 2140.25 | 6.10x |
| pool_spkez_batch | de440_x3 | 1 | 0.96 | 0.27 | 3.55x | 1.19 | 0.33 | 3.61x |
| pool_spkez_batch | de440_x3 | 100 | 556.01 | 23.21 | 23.95x | 579.17 | 30.66 | 18.89x |
| pool_spkez_batch | de440_x3 | 1000 | 1798.43 | 228.60 | 7.87x | 1872.15 | 235.71 | 7.94x |
| pool_spkez_batch | de440_x3 | 10000 | 13789.95 | 2322.23 | 5.94x | 14034.04 | 2713.13 | 5.17x |
| bodn2c | SUN | 10000 | 2032.36 | 875.02 | 2.32x | 2062.34 | 883.88 | 2.33x |
| bodn2c | EARTH | 10000 | 2141.39 | 1070.81 | 2.00x | 2217.86 | 1107.79 | 2.00x |
| bodn2c | MARS BARYCENTER | 10000 | 2807.97 | 2037.96 | 1.38x | 3509.76 | 2160.11 | 1.62x |
| bodn2c | MOON | 10000 | 2096.79 | 987.09 | 2.12x | 2639.84 | 1294.53 | 2.04x |
| bodn2c | JWST | 10000 | 2090.42 | 992.78 | 2.11x | 2130.34 | 1068.26 | 1.99x |
| bodn2c | HST | 10000 | 2093.70 | 864.65 | 2.42x | 2128.24 | 875.02 | 2.43x |
| lsk_dtpool | DELTET/* | 50000 | 9710.94 | 13.56 | 716.15x | 10928.20 | 21.08 | 518.39x |
| lsk_gdpool | DELTET/* | 50000 | 19303.93 | 1683.11 | 11.47x | 19479.74 | 1795.98 | 10.85x |
| cnmfrm | EARTH | 10000 | 6879.87 | 1322.84 | 5.20x | 7054.70 | 1382.76 | 5.10x |
| cidfrm | EARTH(399) | 10000 | 10415.23 | 1239.38 | 8.40x | 10505.40 | 1273.74 | 8.25x |
| namfrm | ITRF93 | 10000 | 2317.21 | 146.19 | 15.85x | 3517.79 | 152.52 | 23.06x |
