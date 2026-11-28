	.file	"wanted_text_xtensa_check.2a49fa0d379f07e7-cgu.0"
	.literal_position
	.literal .LCPI0_0, 65535
	.literal .LCPI0_1, memset
	.literal .LCPI0_2, _RNvNtCs9Mx6SmzW0h0_12wanted_round14countup_assets5glyph
	.literal .LCPI0_3, memset
	.literal .LCPI0_4, _RNvXNtCs9Mx6SmzW0h0_12wanted_round11body_playerNtB2_11SliceReaderNtB2_6ReadAt13read_exact_at
	.literal .LCPI0_5, _RNvXNtCs9Mx6SmzW0h0_12wanted_round11body_playerNtB2_11SliceReaderNtB2_6ReadAt13read_exact_at
	.literal .LCPI0_6, memcpy
	.literal .LCPI0_7, .Lanon.fdf108cebf9bbcd88041d600770dd916.8
	.literal .LCPI0_8, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.text
	.section	.text._RINvNtCs9Mx6SmzW0h0_12wanted_round14countup_assets12read_or_zeroNtNtB4_11body_player11SliceReaderECs3D6oIsrT79z_24wanted_text_xtensa_check,"ax",@progbits
	.p2align	2
	.type	_RINvNtCs9Mx6SmzW0h0_12wanted_round14countup_assets12read_or_zeroNtNtB4_11body_player11SliceReaderECs3D6oIsrT79z_24wanted_text_xtensa_check,@function
_RINvNtCs9Mx6SmzW0h0_12wanted_round14countup_assets12read_or_zeroNtNtB4_11body_player11SliceReaderECs3D6oIsrT79z_24wanted_text_xtensa_check:
	entry	a1, 64
	mov.n	a11, a4
	l32r	a8, .LCPI0_0
	and	a8, a6, a8
	l32i	a4, a1, 64
	bgeu	a5, a8, .LBB0_5
	l32r	a8, .LCPI0_2
	mov.n	a10, a3
	callx8	a8
	beqz	a10, .LBB0_6
	l32r	a8, .LCPI0_0
	and	a8, a5, a8
	l16ui	a9, a10, 10
	bgeu	a8, a9, .LBB0_8
	l16ui	a8, a10, 8
	_slli	a6, a8, 2
	bgeu	a4, a6, .LBB0_9
	movi.n	a2, 6
	retw.n
.LBB0_5:
	movi.n	a11, 0
	l32r	a8, .LCPI0_1
	mov.n	a10, a7
	mov.n	a12, a4
	callx8	a8
	movi	a2, 254
	retw.n
.LBB0_6:
	movi.n	a2, 3
.LBB0_7:
	retw.n
.LBB0_8:
	movi.n	a2, 1
	retw.n
.LBB0_9:
	movi.n	a4, 0
	l32r	a8, .LCPI0_3
	s32i.n	a10, a1, 20
	mov.n	a10, a7
	mov.n	a11, a4
	mov.n	a12, a6
	callx8	a8
	l32i.n	a9, a1, 20
	l32r	a8, .LCPI0_0
	and	a10, a5, a8
	l16ui	a8, a9, 14
	bgeu	a10, a8, .LBB0_11
	mov.n	a10, a4
	j	.LBB0_24
.LBB0_11:
	l32r	a10, .LCPI0_0
	and	a11, a5, a10
	l16ui	a3, a9, 18
	add.n	a12, a3, a8
	and	a12, a12, a10
	mov.n	a10, a4
	bltu	a11, a12, .LBB0_12
	j	.LBB0_24
.LBB0_12:
	l32i.n	a4, a9, 0
	movi.n	a9, 0
	s32i.n	a9, a1, 28
	s32i.n	a9, a1, 16
	s32i.n	a9, a1, 24
	sub	a8, a5, a8
	l32r	a9, .LCPI0_0
	and	a8, a8, a9
	addx4	a11, a8, a4
	addi	a12, a1, 24
	movi.n	a13, 8
	l32r	a8, .LCPI0_4
	mov.n	a10, a2
	callx8	a8
	movi	a9, 255
	beqz	a10, .LBB0_14
	mov.n	a2, a9
	retw.n
.LBB0_14:
	mov.n	a10, a2
	addx4	a8, a3, a4
	addi.n	a8, a8, 4
	movi.n	a2, 1
	l32i.n	a5, a1, 24
	bltu	a5, a8, .LBB0_7
	l32i.n	a3, a1, 28
	bltu	a3, a5, .LBB0_7
	l32i.n	a8, a1, 20
	l32i.n	a8, a8, 4
	bgeu	a8, a3, .LBB0_17
	j	.LBB0_7
.LBB0_17:
	l32i	a8, a1, 72
	sub	a4, a3, a5
	bgeu	a8, a4, .LBB0_19
	movi.n	a2, 6
	retw.n
.LBB0_19:
	l32i	a12, a1, 68
	l32r	a8, .LCPI0_5
	mov.n	a11, a5
	s32i.n	a12, a1, 12
	mov.n	a13, a4
	mov.n	a2, a9
	callx8	a8
	l32i.n	a8, a1, 20
	bnez	a10, .LBB0_7
	movi.n	a2, 2
	bne	a3, a5, .LBB0_25
	l16ui	a8, a8, 16
	s32i.n	a8, a1, 16
	movi.n	a3, 0
.LBB0_22:
	l32i.n	a8, a1, 16
	beq	a3, a8, .LBB0_23
	j	.LBB0_7
.LBB0_23:
	addi.n	a4, a4, 8
	movi.n	a10, 1
.LBB0_24:
	l32i	a8, a1, 76
	l32i.n	a9, a8, 0
	add.n	a9, a9, a10
	s32i.n	a9, a8, 0
	l32i.n	a9, a8, 4
	add.n	a9, a9, a4
	s32i.n	a9, a8, 4
	movi	a2, 254
	retw.n
.LBB0_25:
	movi	a12, 127
	movi.n	a14, -1
	l32i.n	a13, a1, 16
	mov.n	a5, a13
	l32i.n	a15, a1, 12
	s32i.n	a4, a1, 4
	j	.LBB0_27
.LBB0_26:
	mov.n	a5, a9
	mov.n	a13, a3
	bgeu	a5, a4, .LBB0_22
.LBB0_27:
	add.n	a9, a15, a5
	l8ui	a9, a9, 0
	and	a10, a9, a12
	beqz	a10, .LBB0_7
	add.n	a3, a13, a10
	l16ui	a11, a8, 16
	s32i.n	a11, a1, 16
	bgeu	a11, a3, .LBB0_29
	j	.LBB0_7
.LBB0_29:
	sext	a11, a9, 7
	addi.n	a9, a5, 1
	blt	a14, a11, .LBB0_26
	s32i.n	a3, a1, 8
	addx4	a5, a10, a9
	bgeu	a4, a5, .LBB0_31
	j	.LBB0_7
.LBB0_31:
	mov.n	a4, a14
	mov.n	a3, a12
	_slli	a12, a10, 2
	l16ui	a8, a8, 12
	add.n	a8, a13, a8
	addx4	a11, a8, a12
	_slli	a10, a8, 2
	bltu	a6, a11, .LBB0_33
	add.n	a10, a7, a10
	add.n	a11, a15, a9
	l32r	a8, .LCPI0_6
	callx8	a8
	l32i.n	a15, a1, 12
	l32i.n	a8, a1, 20
	mov.n	a12, a3
	mov.n	a14, a4
	l32i.n	a4, a1, 4
	l32i.n	a3, a1, 8
	mov.n	a13, a3
	bltu	a5, a4, .LBB0_27
	j	.LBB0_22
.LBB0_33:
	l32r	a13, .LCPI0_7
	l32r	a8, .LCPI0_8
	mov.n	a12, a6
	callx8	a8
.Lfunc_end0:
	.size	_RINvNtCs9Mx6SmzW0h0_12wanted_round14countup_assets12read_or_zeroNtNtB4_11body_player11SliceReaderECs3D6oIsrT79z_24wanted_text_xtensa_check, .Lfunc_end0-_RINvNtCs9Mx6SmzW0h0_12wanted_round14countup_assets12read_or_zeroNtNtB4_11body_player11SliceReaderECs3D6oIsrT79z_24wanted_text_xtensa_check

	.literal_position
	.literal .LCPI1_0, .Lanon.fdf108cebf9bbcd88041d600770dd916.9
	.literal .LCPI1_1, .Lanon.fdf108cebf9bbcd88041d600770dd916.7
	.literal .LCPI1_2, memcpy
	.literal .LCPI1_3, _RNvMNtNtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resources6matrixNtB2_6Affine5valid
	.literal .LCPI1_4, 3080
	.literal .LCPI1_5, 3064
	.literal .LCPI1_6, 3056
	.literal .LCPI1_7, 3084
	.literal .LCPI1_8, 3076
	.literal .LCPI1_9, 3068
	.literal .LCPI1_10, 3060
	.literal .LCPI1_11, 4704
	.literal .LCPI1_12, 4708
	.literal .LCPI1_13, 4712
	.literal .LCPI1_14, 4716
	.literal .LCPI1_15, 4720
	.literal .LCPI1_16, 4724
	.literal .LCPI1_17, 4728
	.literal .LCPI1_18, 4732
	.literal .LCPI1_19, memcpy
	.literal .LCPI1_20, memcpy
	.literal .LCPI1_21, 7604
	.literal .LCPI1_22, 7605
	.literal .LCPI1_23, 4952
	.literal .LCPI1_24, 7607
	.literal .LCPI1_25, 7596
	.literal .LCPI1_26, 7608
	.literal .LCPI1_27, memcpy
	.literal .LCPI1_28, memcpy
	.literal .LCPI1_29, .LJTI1_0
	.literal .LCPI1_30, memcpy
	.literal .LCPI1_31, memcpy
	.literal .LCPI1_32, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources11fit_content
	.literal .LCPI1_33, memcpy
	.literal .LCPI1_34, memcpy
	.literal .LCPI1_35, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources6bounds
	.literal .LCPI1_36, memcpy
	.literal .LCPI1_37, memcpy
	.literal .LCPI1_38, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources13number_bounds
	.literal .LCPI1_39, memcpy
	.literal .LCPI1_40, _RNvMNtCs9Mx6SmzW0h0_12wanted_round17text_presentationNtB2_5Actor19resolve_measurement
	.literal .LCPI1_41, .Lanon.fdf108cebf9bbcd88041d600770dd916.4
	.literal .LCPI1_42, memcpy
	.literal .LCPI1_43, memcpy
	.literal .LCPI1_44, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources6bounds
	.literal .LCPI1_45, memcpy
	.literal .LCPI1_46, memcpy
	.literal .LCPI1_47, memcpy
	.literal .LCPI1_48, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources11fit_content
	.literal .LCPI1_49, memcpy
	.literal .LCPI1_50, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources13number_matrix
	.literal .LCPI1_51, memcpy
	.literal .LCPI1_52, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources13number_matrix
	.literal .LCPI1_53, _RNvMNtNtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resources6matrixNtB2_6Affine4then
	.literal .LCPI1_54, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation7numbersNtB4_10NumberText12world_bounds
	.literal .LCPI1_55, _RNvMNtNtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resources6matrixNtB2_6Affine4then
	.literal .LCPI1_56, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation7numbersNtB4_10NumberText12world_bounds
	.literal .LCPI1_57, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources5outer
	.literal .LCPI1_58, _RNvMNtNtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resources6matrixNtB2_6Affine14signed_x_scale
	.literal .LCPI1_59, 2147483647
	.literal .LCPI1_60, 2146435072
	.literal .LCPI1_61, __subdf3
	.literal .LCPI1_62, 1071644672
	.literal .LCPI1_63, __muldf3
	.literal .LCPI1_64, __divdf3
	.literal .LCPI1_65, __muldf3
	.literal .LCPI1_66, __subdf3
	.literal .LCPI1_67, -1075838976
	.literal .LCPI1_68, __muldf3
	.literal .LCPI1_69, __divdf3
	.literal .LCPI1_70, __muldf3
	.literal .LCPI1_71, 1072693248
	.literal .LCPI1_72, 1202590843
	.literal .LCPI1_73, -1080788255
	.literal .LCPI1_74, __adddf3
	.literal .LCPI1_75, memcpy
	.literal .LCPI1_76, .Lanon.fdf108cebf9bbcd88041d600770dd916.5
	.literal .LCPI1_77, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.literal .LCPI1_78, __adddf3
	.literal .LCPI1_79, __muldf3
	.literal .LCPI1_80, _RNvNtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resources3set
	.literal .LCPI1_81, memset
	.literal .LCPI1_82, _RNvNtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resources3set
	.literal .LCPI1_83, memcpy
	.literal .LCPI1_84, memcpy
	.literal .LCPI1_85, memcpy
	.literal .LCPI1_86, memcpy
	.literal .LCPI1_87, memcpy
	.literal .LCPI1_88, memcpy
	.literal .LCPI1_89, memset
	.literal .LCPI1_90, .Lanon.fdf108cebf9bbcd88041d600770dd916.6
	.literal .LCPI1_91, memcpy
	.literal .LCPI1_92, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation7numbersNtB4_10NumberText5apply
	.literal .LCPI1_93, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources13number_bounds
	.literal .LCPI1_94, memcpy
	.literal .LCPI1_95, _RNvMNtCs9Mx6SmzW0h0_12wanted_round17text_presentationNtB2_5Actor17set_number_bounds
	.section	.text._RINvNtCs9Mx6SmzW0h0_12wanted_round14countup_assets12read_or_zeroNtNtB4_11body_player11SliceReaderECs3D6oIsrT79z_24wanted_text_xtensa_check,"ax",@progbits
	.section	.text.wanted_resources_apply,"ax",@progbits
	.global	wanted_resources_apply
	.p2align	2
	.type	wanted_resources_apply,@function
wanted_resources_apply:
	entry	a1, 1056
	s32i	a6, a1, 128
	s32i	a4, a1, 144
	movi.n	a7, 1
	s32i	a7, a1, 160
	l32r	a8, .LCPI1_0
	s32i	a8, a1, 132
	s32i	a8, a1, 156
	s32i	a7, a1, 152
	l32r	a8, .LCPI1_1
	s32i	a8, a1, 136
	s32i	a8, a1, 148
	movi.n	a4, 2
	s8i	a4, a1, 164
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a6, a8, 0
	movi	a12, 96
	l32r	a8, .LCPI1_2
	mov.n	a10, a6
	mov.n	a11, a5
	callx8	a8
	l32r	a8, .LCPI1_3
	mov.n	a10, a6
	callx8	a8
	movi	a8, 928
	add.n	a8, a1, a8
	addi	a8, a8, 0
	bnez	a10, .LBB1_1
	j	.LBB1_62
.LBB1_1:
	s32i.n	a8, a1, 16
	s32i.n	a4, a1, 20
	s32i.n	a5, a1, 24
	s32i	a2, a1, 140
	l32r	a8, .LCPI1_4
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 696
	addmi	a8, a3, 3072
	l32i.n	a8, a8, 0
	s32i	a8, a1, 688
	l32r	a8, .LCPI1_5
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 680
	l32r	a8, .LCPI1_6
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 672
	l32r	a8, .LCPI1_7
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 700
	l32r	a8, .LCPI1_8
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 692
	l32r	a8, .LCPI1_9
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 684
	l32r	a8, .LCPI1_10
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 676
	l32r	a8, .LCPI1_11
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 704
	l32r	a8, .LCPI1_12
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 708
	l32r	a8, .LCPI1_13
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 712
	l32r	a8, .LCPI1_14
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 716
	l32r	a8, .LCPI1_15
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 720
	l32r	a8, .LCPI1_16
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 724
	l32r	a8, .LCPI1_17
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 728
	l32r	a8, .LCPI1_18
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 732
	movi	a8, 352
	s32i.n	a8, a1, 4
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 124
	movi	a8, 408
	s32i.n	a8, a1, 8
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 120
	movi	a8, 1256
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 116
	movi	a8, 1260
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 112
	movi	a8, 128
	movi	a9, 168
	add.n	a9, a1, a9
	addi	a6, a9, 0
	add.n	a10, a6, a8
	movi	a8, 416
	add.n	a11, a3, a8
	l32i	a8, a3, 304
	s32i	a8, a1, 108
	l32i	a8, a3, 308
	s32i	a8, a1, 104
	l32i	a8, a3, 320
	s32i	a8, a1, 100
	l32i	a8, a3, 324
	s32i	a8, a1, 96
	l32i	a8, a3, 312
	s32i	a8, a1, 92
	l32i	a8, a3, 316
	s32i	a8, a1, 88
	l32i	a8, a3, 360
	s32i	a8, a1, 84
	l32i	a8, a3, 364
	s32i	a8, a1, 80
	l32i	a8, a3, 376
	s32i	a8, a1, 76
	l32i	a8, a3, 380
	s32i	a8, a1, 72
	l32i	a8, a3, 368
	s32i	a8, a1, 68
	l32i	a8, a3, 372
	s32i.n	a8, a1, 60
	movi.n	a12, 48
	l32r	a8, .LCPI1_19
	callx8	a8
	movi	a8, 464
	s32i.n	a8, a1, 12
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 56
	movi	a8, 471
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	movi	a9, 934
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi	a8, 469
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	movi	a9, 470
	add.n	a9, a3, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	or	a8, a9, a8
	movi	a9, 932
	add.n	a9, a1, a9
	s16i	a8, a9, 0
	movi	a8, 465
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	movi	a9, 466
	add.n	a9, a3, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	or	a8, a9, a8
	movi	a9, 467
	add.n	a9, a3, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 16
	movi	a10, 468
	add.n	a10, a3, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 24
	or	a9, a10, a9
	or	a8, a9, a8
	s32i	a8, a1, 928
	movi	a8, 1430
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 64
	movi	a8, 560
	add.n	a11, a3, a8
	l32i	a8, a3, 704
	s32i.n	a8, a1, 32
	l32i	a5, a3, 708
	movi	a8, 928
	add.n	a8, a1, a8
	addi	a8, a8, 0
	s32i.n	a8, a1, 52
	addi.n	a10, a8, 7
	movi.n	a12, 56
	l32r	a8, .LCPI1_20
	callx8	a8
	l32r	a8, .LCPI1_21
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 48
	l32r	a8, .LCPI1_22
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 44
	l32r	a8, .LCPI1_23
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i.n	a8, a1, 40
	l32r	a8, .LCPI1_24
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 36
	l32r	a8, .LCPI1_25
	add.n	a8, a3, a8
	mov.n	a2, a7
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 28
	l32r	a8, .LCPI1_26
	add.n	a8, a3, a8
	l8ui	a7, a8, 0
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 64
	l32r	a8, .LCPI1_27
	mov.n	a4, a6
	mov.n	a10, a6
	callx8	a8
	l32i.n	a10, a1, 56
	s32i	a5, a1, 292
	l32i.n	a8, a1, 32
	s32i	a8, a1, 288
	l32i.n	a8, a1, 60
	s32i	a8, a1, 284
	l32i	a8, a1, 68
	s32i	a8, a1, 280
	l32i	a8, a1, 72
	s32i	a8, a1, 276
	l32i	a8, a1, 76
	s32i	a8, a1, 272
	l32i	a8, a1, 80
	s32i	a8, a1, 268
	l32i	a8, a1, 84
	s32i	a8, a1, 264
	l32i	a8, a1, 88
	s32i	a8, a1, 252
	l32i	a8, a1, 92
	s32i	a8, a1, 248
	l32i	a8, a1, 96
	s32i	a8, a1, 244
	l32i	a8, a1, 100
	s32i	a8, a1, 240
	l32i	a8, a1, 104
	s32i	a8, a1, 236
	l32i	a8, a1, 108
	s32i	a8, a1, 232
	l32i	a8, a1, 112
	s32i	a8, a1, 260
	l32i	a8, a1, 116
	s32i	a8, a1, 256
	mov.n	a6, a2
	and	a9, a7, a2
	movi.n	a5, 0
	mov.n	a8, a10
	bne	a9, a5, .LBB1_3
	mov.n	a8, a6
.LBB1_3:
	l32i.n	a9, a1, 28
	bne	a9, a5, .LBB1_5
	mov.n	a8, a10
.LBB1_5:
	movi	a9, 344
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi	a8, 177
	add.n	a10, a4, a8
	movi.n	a12, 63
	l32r	a8, .LCPI1_28
	l32i.n	a11, a1, 52
	callx8	a8
	l32i.n	a8, a1, 36
	movi	a9, 420
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	l32i.n	a8, a1, 40
	movi	a9, 419
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	l32i.n	a8, a1, 44
	movi	a9, 418
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	l32i.n	a8, a1, 48
	movi	a9, 417
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi	a8, 416
	add.n	a8, a1, a8
	s8i	a7, a8, 0
	movi.n	a9, 12
	mov.n	a2, a6
	mov.n	a8, a2
	l32i	a4, a1, 140
	l32i	a10, a1, 64
	beq	a10, a9, .LBB1_7
	mov.n	a8, a5
.LBB1_7:
	movi	a9, 410
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	l32i	a8, a1, 120
	movi	a9, 409
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	l32i	a8, a1, 124
	movi	a9, 408
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	l32i	a12, a1, 144
	l8ui	a8, a12, 0
	addi.n	a8, a8, -1
	movi.n	a9, 7
	bgeu	a9, a8, .LBB1_8
	j	.LBB1_63
.LBB1_8:
	l32r	a9, .LCPI1_29
	addx4	a8, a8, a9
	l32i.n	a8, a8, 0
	jx	a8
.LBB1_9:
	l8ui	a7, a12, 49
	movi.n	a9, 1
	movi.n	a8, 0
	mov.n	a10, a9
	bne	a7, a8, .LBB1_11
	mov.n	a10, a8
.LBB1_11:
	movi	a11, 136
	mull	a10, a10, a11
	add.n	a10, a4, a10
	movi	a11, 736
	add.n	a10, a10, a11
	s32i	a10, a1, 128
	and	a9, a7, a9
	movi	a10, 1056
	add.n	a10, a4, a10
	l8ui	a4, a10, 0
	addi	a6, a12, 50
	addi.n	a11, a12, 8
	l32i	a13, a1, 132
	bnez	a9, .LBB1_12
	j	.LBB1_47
.LBB1_12:
	l32i.n	a9, a1, 16
	addi	a9, a9, 20
	l32r	a10, .LCPI1_90
	mov.n	a12, a8
	mov.n	a13, a8
	j	.LBB1_48
.LBB1_13:
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a6, a8, 0
	movi	a5, 96
	l32r	a8, .LCPI1_49
	mov.n	a10, a6
	l32i.n	a2, a1, 24
	mov.n	a11, a2
	mov.n	a12, a5
	callx8	a8
	movi	a8, 424
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 168
	add.n	a8, a1, a8
	addi	a3, a8, 0
	movi.n	a7, 0
	l32r	a8, .LCPI1_50
	mov.n	a11, a4
	mov.n	a12, a3
	mov.n	a13, a6
	mov.n	a14, a7
	callx8	a8
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a6, a8, 0
	l32r	a8, .LCPI1_51
	mov.n	a10, a6
	mov.n	a11, a2
	mov.n	a12, a5
	callx8	a8
	movi	a8, 520
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a5, 1
	l32r	a8, .LCPI1_52
	mov.n	a11, a4
	mov.n	a12, a3
	mov.n	a13, a6
	mov.n	a14, a5
	callx8	a8
	l32i.n	a8, a4, 60
	l32i.n	a9, a4, 56
	and	a8, a9, a8
	mov.n	a2, a4
	bnei	a8, -1, .LBB1_14
	j	.LBB1_62
.LBB1_14:
	l32i	a8, a2, 388
	l32i	a9, a2, 372
	l32i	a10, a2, 356
	l32i	a11, a2, 364
	l32i	a12, a2, 380
	s32i	a7, a1, 748
	l32i	a13, a2, 384
	l32i	a14, a2, 368
	l32i	a15, a2, 352
	l32i	a6, a2, 360
	l32i	a4, a2, 376
	s32i	a7, a1, 744
	s32i	a7, a1, 740
	s32i	a7, a1, 736
	s32i	a7, a1, 720
	s32i	a7, a1, 724
	s32i	a7, a1, 704
	s32i	a7, a1, 708
	s32i	a7, a1, 692
	s32i	a7, a1, 688
	s32i	a7, a1, 684
	s32i	a7, a1, 680
	s32i	a4, a1, 672
	s32i	a12, a1, 676
	s32i	a6, a1, 728
	s32i	a11, a1, 732
	s32i	a4, a1, 712
	s32i	a12, a1, 716
	s32i	a15, a1, 696
	s32i	a10, a1, 700
	s32i	a14, a1, 760
	s32i	a9, a1, 764
	s32i	a13, a1, 752
	s32i	a8, a1, 756
	movi	a8, 928
	add.n	a8, a1, a8
	addi	a6, a8, 0
	movi	a8, 424
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a12, a8, 0
	l32r	a8, .LCPI1_53
	mov.n	a10, a6
	callx8	a8
	l32i.n	a8, a1, 12
	add.n	a11, a2, a8
	movi	a8, 616
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI1_54
	mov.n	a12, a6
	callx8	a8
	l32i	a9, a1, 620
	l32i	a8, a1, 616
	and	a9, a8, a9
	bnei	a9, -1, .LBB1_15
	j	.LBB1_62
.LBB1_15:
	and	a8, a8, a5
	bnez	a8, .LBB1_16
	j	.LBB1_62
.LBB1_16:
	movi	a8, 626
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	_slli	a8, a8, 8
	movi	a9, 625
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	or	a8, a8, a9
	movi	a9, 627
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 16
	movi	a10, 628
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 24
	or	a9, a10, a9
	or	a4, a9, a8
	movi	a8, 630
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	_slli	a8, a8, 8
	movi	a9, 629
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	or	a8, a8, a9
	movi	a9, 631
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 16
	or	a8, a8, a9
	s32i	a8, a1, 144
	l32i	a8, a1, 652
	s32i	a8, a1, 136
	l32i	a8, a1, 648
	s32i	a8, a1, 132
	movi	a8, 624
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 128
	l32i	a8, a2, 444
	l32i	a9, a2, 428
	l32i	a10, a2, 412
	l32i	a11, a2, 420
	l32i	a12, a2, 436
	s32i	a7, a1, 748
	l32i	a13, a2, 440
	l32i	a14, a2, 424
	l32i	a15, a2, 408
	l32i	a6, a2, 416
	l32i	a3, a2, 432
	s32i	a7, a1, 744
	s32i	a7, a1, 740
	s32i	a7, a1, 736
	s32i	a7, a1, 720
	s32i	a7, a1, 724
	s32i	a7, a1, 704
	s32i	a7, a1, 708
	s32i	a7, a1, 692
	s32i	a7, a1, 688
	s32i	a7, a1, 684
	s32i	a7, a1, 680
	s32i	a3, a1, 672
	s32i	a12, a1, 676
	s32i	a6, a1, 728
	s32i	a11, a1, 732
	s32i	a3, a1, 712
	s32i	a12, a1, 716
	s32i	a15, a1, 696
	s32i	a10, a1, 700
	s32i	a14, a1, 760
	s32i	a9, a1, 764
	s32i	a13, a1, 752
	s32i	a8, a1, 756
	movi	a8, 928
	add.n	a8, a1, a8
	addi	a6, a8, 0
	movi	a8, 520
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a12, a8, 0
	l32r	a8, .LCPI1_55
	mov.n	a10, a6
	callx8	a8
	movi	a8, 600
	add.n	a11, a2, a8
	mov.n	a2, a4
	movi	a8, 616
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI1_56
	mov.n	a12, a6
	callx8	a8
	movi.n	a3, 8
	ssl	a3
	l32i	a8, a1, 144
	src	a4, a8, a2
	l32i	a9, a1, 620
	l32i	a8, a1, 616
	and	a9, a8, a9
	bnei	a9, -1, .LBB1_17
	j	.LBB1_62
.LBB1_17:
	and	a8, a8, a5
	l32i	a11, a1, 140
	bnez	a8, .LBB1_18
	j	.LBB1_62
.LBB1_18:
	movi	a8, 626
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 104
	movi	a8, 625
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 116
	movi	a8, 627
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 100
	movi	a8, 628
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 96
	movi	a8, 630
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 92
	movi	a8, 629
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 112
	movi	a8, 631
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 108
	l32i	a8, a1, 652
	s32i	a8, a1, 144
	l32i	a8, a1, 648
	s32i	a8, a1, 124
	movi	a8, 624
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 120
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a6, a8, 0
	movi	a8, 168
	add.n	a8, a1, a8
	addi	a12, a8, 0
	l32r	a8, .LCPI1_57
	mov.n	a10, a6
	l32i.n	a13, a1, 24
	callx8	a8
	l32r	a8, .LCPI1_58
	mov.n	a10, a6
	callx8	a8
	l32r	a8, .LCPI1_59
	and	a8, a11, a8
	l32r	a9, .LCPI1_60
	mov.n	a13, a5
	bge	a9, a8, .LBB1_19
	j	.LBB1_64
.LBB1_19:
	mov.n	a13, a7
	mov.n	a12, a5
	bne	a10, a7, .LBB1_20
	j	.LBB1_65
.LBB1_20:
	bne	a8, a9, .LBB1_21
	j	.LBB1_66
.LBB1_21:
	mov.n	a12, a13
	or	a14, a10, a8
	mov.n	a13, a5
	beq	a14, a7, .LBB1_22
	j	.LBB1_67
.LBB1_22:
	xor	a8, a8, a9
	or	a8, a10, a8
	bne	a8, a7, .LBB1_23
	j	.LBB1_68
.LBB1_23:
	mov.n	a5, a7
	or	a8, a13, a5
	or	a8, a8, a12
	l32i	a6, a1, 140
	bnez	a8, .LBB1_75
	j	.LBB1_69
.LBB1_75:
	j	.LBB1_62
.LBB1_24:
	l32i.n	a8, a4, 60
	l32i.n	a9, a4, 56
	and	a8, a9, a8
	beqi	a8, -1, .LBB1_25
	j	.LBB1_62
.LBB1_25:
	l32i	a8, a12, 300
	s32i	a8, a1, 128
	l32i	a7, a12, 296
	l32i.n	a3, a12, 28
	l32i.n	a5, a12, 24
	l32i.n	a8, a12, 20
	s32i	a8, a1, 136
	l32i.n	a4, a12, 16
	l32i.n	a8, a12, 12
	s32i	a8, a1, 124
	l32i.n	a6, a12, 8
	l8ui	a2, a12, 88
	movi.n	a11, 0
	movi	a8, 800
	add.n	a8, a1, a8
	s8i	a11, a8, 0
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a12, 72
	l32r	a8, .LCPI1_81
	callx8	a8
	l32i.n	a8, a1, 20
	movi	a9, 792
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi.n	a8, 1
	s32i	a8, a1, 132
	and	a8, a2, a8
	mov.n	a12, a5
	mov.n	a13, a3
	beqz	a8, .LBB1_27
	movi.n	a8, 1
	and	a8, a6, a8
	mov.n	a12, a4
	l32i	a13, a1, 136
	beqz	a8, .LBB1_62
.LBB1_27:
	movi	a8, 1056
	l32i	a9, a1, 140
	add.n	a8, a9, a8
	l8ui	a14, a8, 0
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a11, 0
	movi	a8, 148
	add.n	a8, a1, a8
	addi	a15, a8, 0
	l32r	a8, .LCPI1_82
	s32i	a11, a1, 120
	callx8	a8
	movi	a8, 255
	and	a9, a10, a8
	beq	a9, a8, .LBB1_28
	j	.LBB1_62
.LBB1_28:
	movi	a8, 240
	l32i	a9, a1, 144
	add.n	a8, a9, a8
	s32i	a8, a1, 112
	addi	a8, a9, 89
	s32i	a8, a1, 108
	addi	a11, a9, 32
	s32i	a7, a1, 116
	l32i	a7, a1, 140
	s32i	a5, a7, 72
	s32i	a4, a7, 64
	s32i.n	a6, a7, 56
	s32i	a3, a7, 76
	l32i	a8, a1, 136
	s32i	a8, a7, 68
	l32i	a8, a1, 124
	s32i.n	a8, a7, 60
	addi	a10, a7, 80
	movi.n	a3, 56
	l32r	a8, .LCPI1_83
	mov.n	a12, a3
	callx8	a8
	s8i	a2, a7, 136
	movi	a8, 137
	add.n	a10, a7, a8
	movi	a12, 151
	l32r	a8, .LCPI1_84
	l32i	a11, a1, 108
	callx8	a8
	movi	a8, 288
	add.n	a10, a7, a8
	l32r	a8, .LCPI1_85
	l32i	a6, a1, 112
	mov.n	a11, a6
	mov.n	a12, a3
	callx8	a8
	l32i	a8, a1, 128
	s32i	a8, a7, 348
	l32i	a8, a1, 116
	s32i	a8, a7, 344
	l32i.n	a8, a1, 4
	add.n	a10, a7, a8
	movi	a8, 184
	l32i	a9, a1, 144
	add.n	a11, a9, a8
	l32r	a8, .LCPI1_86
	mov.n	a12, a3
	callx8	a8
	l32i.n	a8, a1, 8
	add.n	a10, a7, a8
	l32r	a8, .LCPI1_87
	mov.n	a11, a6
	mov.n	a12, a3
	callx8	a8
	l32i.n	a8, a1, 12
	add.n	a10, a7, a8
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 136
	l32r	a8, .LCPI1_88
	callx8	a8
	movi	a8, 600
	add.n	a10, a7, a8
	movi.n	a12, 72
	l32r	a8, .LCPI1_89
	l32i	a6, a1, 120
	mov.n	a11, a6
	callx8	a8
	movi	a8, 728
	add.n	a8, a7, a8
	s8i	a6, a8, 0
	movi	a8, 720
	add.n	a8, a7, a8
	l32i.n	a9, a1, 20
	s8i	a9, a8, 0
	l32i	a2, a1, 132
	retw.n
.LBB1_29:
	l32i.n	a8, a4, 60
	l32i.n	a9, a4, 56
	and	a8, a9, a8
	bnei	a8, -1, .LBB1_30
	j	.LBB1_62
.LBB1_30:
	l8ui	a8, a4, 136
	beqz	a8, .LBB1_52
	addi	a11, a4, 56
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a12, 88
	l32r	a8, .LCPI1_75
	callx8	a8
	movi	a8, 755
	add.n	a8, a1, a8
	l8ui	a11, a8, 0
	bltui	a11, 6, .LBB1_32
	j	.LBB1_74
.LBB1_32:
	movi	a8, 753
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	movi.n	a2, 1
	and	a9, a8, a2
	movi.n	a10, 0
	beq	a9, a10, .LBB1_33
	j	.LBB1_53
.LBB1_33:
	mov.n	a8, a10
	j	.LBB1_54
.LBB1_34:
	l32i.n	a8, a4, 0
	movi.n	a2, 1
	and	a8, a8, a2
	beqz	a8, .LBB1_62
	addi.n	a11, a4, 8
	movi	a8, 928
	add.n	a8, a1, a8
	addi	a6, a8, 0
	movi.n	a5, 48
	l32r	a8, .LCPI1_30
	mov.n	a10, a6
	mov.n	a12, a5
	callx8	a8
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a7, a8, 0
	addi.n	a10, a7, 8
	l32r	a8, .LCPI1_31
	l32i	a11, a1, 128
	mov.n	a12, a5
	callx8	a8
	movi.n	a8, 0
	s32i	a8, a1, 676
	s32i	a2, a1, 672
	movi	a8, 168
	add.n	a8, a1, a8
	addi	a11, a8, 0
	l32r	a8, .LCPI1_32
	mov.n	a10, a4
	l32i.n	a12, a1, 24
	mov.n	a13, a6
	mov.n	a14, a7
	j	.LBB1_41
.LBB1_36:
	movi	a8, 1052
	add.n	a8, a4, a8
	l32r	a9, .LCPI1_41
	l32i.n	a10, a9, 20
	s32i.n	a10, a8, 0
	movi	a8, 1048
	add.n	a8, a4, a8
	l32i.n	a10, a9, 16
	s32i.n	a10, a8, 0
	movi	a8, 1044
	add.n	a8, a4, a8
	l32i.n	a10, a9, 12
	s32i.n	a10, a8, 0
	movi	a8, 1040
	add.n	a8, a4, a8
	l32i.n	a10, a9, 8
	s32i.n	a10, a8, 0
	movi	a8, 1036
	add.n	a8, a4, a8
	l32i.n	a10, a9, 4
	s32i.n	a10, a8, 0
	movi	a8, 1032
	add.n	a8, a4, a8
	l32i.n	a9, a9, 0
	s32i.n	a9, a8, 0
	retw.n
.LBB1_37:
	l32i.n	a8, a4, 4
	l32i.n	a9, a4, 0
	or	a8, a9, a8
	beqz	a8, .LBB1_63
	movi	a8, 1052
	add.n	a8, a4, a8
	l32r	a9, .LCPI1_41
	l32i.n	a10, a9, 20
	s32i.n	a10, a8, 0
	movi	a8, 1048
	add.n	a8, a4, a8
	l32i.n	a10, a9, 16
	s32i.n	a10, a8, 0
	movi	a8, 1044
	add.n	a8, a4, a8
	l32i.n	a10, a9, 12
	s32i.n	a10, a8, 0
	movi	a8, 1040
	add.n	a8, a4, a8
	l32i.n	a10, a9, 8
	s32i.n	a10, a8, 0
	movi	a8, 1036
	add.n	a8, a4, a8
	l32i.n	a10, a9, 4
	s32i.n	a10, a8, 0
	movi	a8, 1032
	add.n	a8, a4, a8
	l32i.n	a9, a9, 0
	s32i.n	a9, a8, 0
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a7, a8, 0
	movi	a8, 168
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 256
	l32r	a8, .LCPI1_42
	mov.n	a10, a7
	callx8	a8
	movi	a8, 928
	add.n	a8, a1, a8
	addi	a6, a8, 0
	movi	a12, 96
	l32r	a8, .LCPI1_43
	mov.n	a10, a6
	l32i.n	a11, a1, 24
	callx8	a8
	movi	a8, 520
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI1_44
	mov.n	a11, a4
	mov.n	a12, a7
	mov.n	a13, a6
	callx8	a8
	l32i	a8, a1, 524
	l32i	a7, a1, 520
	and	a8, a7, a8
	bnei	a8, -1, .LBB1_39
	j	.LBB1_62
.LBB1_39:
	movi	a8, 528
	add.n	a8, a1, a8
	l8ui	a6, a8, 0
	movi	a8, 520
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi.n	a11, a8, 9
	movi	a8, 424
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a12, 47
	l32r	a8, .LCPI1_45
	callx8	a8
	movi.n	a2, 1
	and	a8, a7, a2
	beqz	a8, .LBB1_63
	movi	a8, 928
	add.n	a8, a1, a8
	s8i	a6, a8, 0
	movi	a8, 928
	add.n	a8, a1, a8
	addi	a6, a8, 0
	or	a10, a6, a2
	movi	a8, 424
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 47
	l32r	a8, .LCPI1_46
	callx8	a8
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a5, a8, 0
	addi.n	a10, a5, 8
	movi.n	a12, 48
	l32r	a8, .LCPI1_47
	l32i	a11, a1, 128
	callx8	a8
	movi.n	a8, 0
	s32i	a8, a1, 676
	s32i	a2, a1, 672
	movi	a8, 168
	add.n	a8, a1, a8
	addi	a11, a8, 0
	l32r	a8, .LCPI1_48
	mov.n	a10, a4
	l32i.n	a12, a1, 24
	mov.n	a13, a6
	mov.n	a14, a5
.LBB1_41:
	callx8	a8
	j	.LBB1_61
.LBB1_42:
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a7, a8, 0
	movi	a8, 168
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 256
	l32r	a8, .LCPI1_33
	mov.n	a10, a7
	callx8	a8
	movi	a8, 928
	add.n	a8, a1, a8
	addi	a6, a8, 0
	movi	a12, 96
	l32r	a8, .LCPI1_34
	mov.n	a10, a6
	l32i.n	a11, a1, 24
	callx8	a8
	movi	a8, 520
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI1_35
	mov.n	a11, a4
	mov.n	a12, a7
	mov.n	a13, a6
	callx8	a8
	l32i	a8, a1, 524
	l32i	a6, a1, 520
	and	a8, a6, a8
	bnei	a8, -1, .LBB1_43
	j	.LBB1_62
.LBB1_43:
	movi	a8, 528
	add.n	a8, a1, a8
	l8ui	a7, a8, 0
	movi	a8, 520
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi.n	a11, a8, 9
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a12, 47
	l32r	a8, .LCPI1_36
	callx8	a8
	movi.n	a2, 1
	and	a8, a6, a2
	beqz	a8, .LBB1_62
	movi.n	a8, 0
	s32i.n	a8, a4, 4
	s32i.n	a2, a4, 0
	s8i	a7, a4, 8
	addi.n	a10, a4, 9
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 47
	l32r	a8, .LCPI1_37
	callx8	a8
	movi.n	a8, -1
	s32i.n	a8, a4, 60
	s32i.n	a8, a4, 56
	movi	a8, 928
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 168
	add.n	a8, a1, a8
	addi	a12, a8, 0
	l32r	a8, .LCPI1_38
	mov.n	a11, a4
	l32i.n	a13, a1, 24
	callx8	a8
	l32i	a9, a1, 932
	l32i	a8, a1, 928
	and	a9, a8, a9
	bnei	a9, -1, .LBB1_45
	j	.LBB1_62
.LBB1_45:
	movi	a9, 959
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	movi	a10, 542
	add.n	a10, a1, a10
	s8i	a9, a10, 0
	movi	a9, 958
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 957
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 540
	add.n	a10, a1, a10
	s16i	a9, a10, 0
	movi	a9, 938
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 937
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 939
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 16
	movi	a11, 940
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	s32i	a9, a1, 520
	movi	a9, 942
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 941
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 943
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 16
	movi	a11, 944
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	s32i	a9, a1, 524
	movi	a9, 946
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 945
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 947
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 16
	movi	a11, 948
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	s32i	a9, a1, 528
	movi	a9, 950
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 949
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 951
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 16
	movi	a11, 952
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	s32i	a9, a1, 532
	movi	a9, 954
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 953
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 955
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 16
	movi	a11, 956
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	s32i	a9, a1, 536
	and	a8, a8, a2
	beqz	a8, .LBB1_62
	movi	a8, 936
	add.n	a8, a1, a8
	l8ui	a7, a8, 0
	movi	a8, 928
	add.n	a8, a1, a8
	addi	a6, a8, 0
	or	a10, a6, a2
	movi	a8, 520
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 23
	l32r	a8, .LCPI1_39
	callx8	a8
	movi	a8, 928
	add.n	a8, a1, a8
	s8i	a7, a8, 0
	l32r	a8, .LCPI1_40
	mov.n	a10, a3
	mov.n	a11, a6
	callx8	a8
	j	.LBB1_61
.LBB1_47:
	l32i.n	a9, a1, 16
	addi.n	a9, a9, 12
	movi.n	a10, 0
	movi.n	a12, 1
.LBB1_48:
	movi	a14, 962
	add.n	a14, a1, a14
	s8i	a8, a14, 0
	movi	a14, 961
	add.n	a14, a1, a14
	s8i	a12, a14, 0
	l32i.n	a12, a1, 20
	movi	a14, 960
	add.n	a14, a1, a14
	s8i	a12, a14, 0
	movi.n	a2, 1
	s32i.n	a2, a9, 0
	s32i	a8, a1, 952
	s32i	a10, a1, 944
	s32i	a13, a1, 936
	s32i	a2, a1, 932
	l32i	a8, a1, 136
	s32i	a8, a1, 928
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a5, a8, 0
	movi.n	a12, 41
	l32r	a8, .LCPI1_91
	mov.n	a10, a5
	callx8	a8
	movi	a8, 713
	add.n	a8, a1, a8
	s8i	a7, a8, 0
	l16ui	a8, a6, 0
	movi	a9, 714
	add.n	a9, a1, a9
	s16i	a8, a9, 0
	l16ui	a8, a6, 2
	movi	a9, 716
	add.n	a9, a1, a9
	s16i	a8, a9, 0
	l16ui	a8, a6, 4
	movi	a9, 718
	add.n	a9, a1, a9
	s16i	a8, a9, 0
	and	a12, a4, a2
	movi	a8, 928
	add.n	a8, a1, a8
	addi	a13, a8, 0
	l32r	a8, .LCPI1_92
	l32i	a10, a1, 128
	mov.n	a11, a5
	callx8	a8
	movi	a5, 255
	and	a8, a10, a5
	l32i	a11, a1, 140
	beq	a8, a5, .LBB1_49
	j	.LBB1_62
.LBB1_49:
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 168
	add.n	a8, a1, a8
	addi	a12, a8, 0
	l32r	a8, .LCPI1_93
	l32i.n	a13, a1, 24
	callx8	a8
	l32i	a9, a1, 676
	l32i	a8, a1, 672
	and	a9, a8, a9
	bnei	a9, -1, .LBB1_50
	j	.LBB1_62
.LBB1_50:
	movi	a9, 703
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	movi	a10, 950
	add.n	a10, a1, a10
	s8i	a9, a10, 0
	movi	a9, 702
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 701
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 948
	add.n	a10, a1, a10
	s16i	a9, a10, 0
	movi	a9, 682
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 681
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 683
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 16
	movi	a11, 684
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	s32i	a9, a1, 928
	movi	a9, 686
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 685
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 687
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 16
	movi	a11, 688
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	s32i	a9, a1, 932
	movi	a9, 690
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 689
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 691
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 16
	movi	a11, 692
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	s32i	a9, a1, 936
	movi	a9, 694
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 693
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 695
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 16
	movi	a11, 696
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	s32i	a9, a1, 940
	movi	a9, 698
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 697
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 699
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 16
	movi	a11, 700
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	s32i	a9, a1, 944
	and	a8, a8, a2
	beqz	a8, .LBB1_63
	movi	a8, 680
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	movi	a9, 672
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi.n	a2, 1
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a6, a8, 0
	or	a10, a6, a2
	movi	a8, 928
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 23
	l32r	a8, .LCPI1_94
	callx8	a8
	l32r	a8, .LCPI1_95
	mov.n	a10, a3
	mov.n	a11, a6
	callx8	a8
	and	a8, a10, a5
	beq	a8, a5, .LBB1_76
	j	.LBB1_62
.LBB1_76:
	j	.LBB1_63
.LBB1_52:
	movi.n	a8, 0
	s32i	a8, a4, 364
	s32i	a8, a4, 360
	s32i	a8, a4, 356
	s32i	a8, a4, 352
	retw.n
.LBB1_53:
	l32r	a8, .LCPI1_71
.LBB1_54:
	beqz	a11, .LBB1_60
	_slli	a7, a11, 3
	movi	a8, 672
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi	a6, a8, 32
	beqz	a9, .LBB1_58
	l32r	a8, .LCPI1_71
	l32r	a5, .LCPI1_79
.LBB1_57:
	l32i.n	a12, a6, 0
	l32i.n	a13, a6, 4
	mov.n	a11, a8
	callx8	a5
	mov.n	a8, a11
	addi	a7, a7, -8
	addi.n	a6, a6, 8
	bnez	a7, .LBB1_57
	j	.LBB1_60
.LBB1_58:
	l32r	a5, .LCPI1_78
	mov.n	a8, a10
.LBB1_59:
	l32i.n	a12, a6, 0
	l32i.n	a13, a6, 4
	mov.n	a11, a8
	callx8	a5
	mov.n	a8, a11
	addi	a7, a7, -8
	addi.n	a6, a6, 8
	bnez	a7, .LBB1_59
.LBB1_60:
	movi	a9, 600
	add.n	a9, a4, a9
	movi	a11, 1056
	add.n	a11, a4, a11
	l8ui	a14, a11, 0
	movi	a11, 148
	add.n	a11, a1, a11
	addi	a15, a11, 0
	l32r	a7, .LCPI1_80
	mov.n	a12, a10
	mov.n	a10, a9
	mov.n	a11, a2
	mov.n	a13, a8
	callx8	a7
.LBB1_61:
	movi	a8, 255
	and	a9, a10, a8
	beq	a9, a8, .LBB1_63
.LBB1_62:
	movi.n	a2, 0
	retw.n
.LBB1_63:
	retw.n
.LBB1_64:
	mov.n	a12, a5
	beq	a10, a7, .LBB1_65
	j	.LBB1_20
.LBB1_65:
	mov.n	a12, a7
	beq	a8, a9, .LBB1_66
	j	.LBB1_21
.LBB1_66:
	or	a14, a10, a8
	mov.n	a13, a5
	bne	a14, a7, .LBB1_67
	j	.LBB1_22
.LBB1_67:
	mov.n	a13, a7
	xor	a8, a8, a9
	or	a8, a10, a8
	beq	a8, a7, .LBB1_68
	j	.LBB1_23
.LBB1_68:
	or	a8, a13, a5
	or	a8, a8, a12
	l32i	a6, a1, 140
	bnez	a8, .LBB1_62
.LBB1_69:
	l32i.n	a8, a6, 60
	l32i.n	a9, a6, 56
	and	a8, a9, a8
	beqi	a8, -1, .LBB1_62
	movi	a15, 255
	s32i	a15, a1, 88
	l32i	a8, a1, 104
	_slli	a8, a8, 8
	l32i	a9, a1, 100
	_slli	a9, a9, 16
	l32i	a12, a1, 96
	_slli	a12, a12, 24
	l32i	a13, a1, 92
	_slli	a13, a13, 8
	l32i	a14, a1, 128
	and	a14, a14, a15
	_slli	a15, a2, 8
	l32i	a7, a1, 116
	or	a8, a8, a7
	or	a9, a12, a9
	l32i	a12, a1, 112
	or	a13, a13, a12
	l32i	a12, a1, 108
	_slli	a7, a12, 16
	or	a12, a15, a14
	or	a8, a9, a8
	s32i	a8, a1, 128
	or	a8, a13, a7
	s32i	a8, a1, 116
	movi.n	a7, 0
	s32i	a7, a6, 364
	s32i	a7, a6, 360
	s32i	a7, a6, 420
	s32i	a7, a6, 416
	l32r	a8, .LCPI1_61
	mov.n	a2, a10
	l32i	a10, a1, 132
	mov.n	a5, a11
	l32i	a11, a1, 136
	mov.n	a13, a4
	callx8	a8
	l32r	a13, .LCPI1_62
	l32r	a8, .LCPI1_63
	mov.n	a12, a7
	callx8	a8
	l32r	a8, .LCPI1_64
	mov.n	a12, a2
	mov.n	a13, a5
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	l32r	a8, .LCPI1_65
	mov.n	a10, a2
	mov.n	a11, a5
	callx8	a8
	mov.n	a4, a10
	s32i	a11, a1, 136
	s32i	a11, a6, 412
	s32i	a4, a6, 408
	ssl	a3
	l32i	a3, a1, 88
	l32i	a9, a1, 128
	l32i	a8, a1, 116
	src	a13, a8, a9
	l32i	a8, a1, 120
	and	a8, a8, a3
	_slli	a9, a9, 8
	or	a12, a9, a8
	l32r	a8, .LCPI1_66
	l32i	a10, a1, 124
	l32i	a11, a1, 144
	callx8	a8
	l32r	a13, .LCPI1_67
	l32r	a8, .LCPI1_68
	mov.n	a12, a7
	callx8	a8
	l32r	a8, .LCPI1_69
	mov.n	a12, a2
	mov.n	a13, a5
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	l32r	a8, .LCPI1_70
	mov.n	a10, a2
	mov.n	a11, a5
	callx8	a8
	s32i	a11, a6, 356
	s32i	a10, a6, 352
	l8ui	a8, a6, 144
	bnei	a8, 1, .LBB1_73
	l8ui	a8, a6, 145
	addi.n	a8, a8, -1
	and	a8, a8, a3
	movi.n	a9, 1
	bltu	a9, a8, .LBB1_73
	l32r	a8, .LCPI1_71
	s32i	a8, a6, 380
	s32i	a7, a6, 376
	s32i	a8, a6, 436
	s32i	a7, a6, 432
	l32r	a12, .LCPI1_72
	l32r	a13, .LCPI1_73
	l32r	a8, .LCPI1_74
	mov.n	a10, a4
	l32i	a11, a1, 136
	callx8	a8
	s32i	a11, a6, 412
	s32i	a10, a6, 408
.LBB1_73:
	movi.n	a2, 1
	retw.n
.LBB1_74:
	movi.n	a10, 0
	movi.n	a12, 5
	l32r	a13, .LCPI1_76
	l32r	a8, .LCPI1_77
	callx8	a8
.Lfunc_end1:
	.size	wanted_resources_apply, .Lfunc_end1-wanted_resources_apply
	.section	.rodata.wanted_resources_apply,"a",@progbits
	.p2align	2, 0x0
.LJTI1_0:
	.word	.LBB1_9
	.word	.LBB1_36
	.word	.LBB1_24
	.word	.LBB1_29
	.word	.LBB1_13
	.word	.LBB1_37
	.word	.LBB1_42
	.word	.LBB1_34

	.section	.text.wanted_resources_bytes,"ax",@progbits
	.global	wanted_resources_bytes
	.p2align	2
	.type	wanted_resources_bytes,@function
wanted_resources_bytes:
	entry	a1, 32
	movi	a2, 1064
	retw.n
.Lfunc_end2:
	.size	wanted_resources_bytes, .Lfunc_end2-wanted_resources_bytes

	.literal_position
	.literal .LCPI3_0, memset
	.literal .LCPI3_1, _RNvXNtCs9Mx6SmzW0h0_12wanted_round11body_playerNtB2_11SliceReaderNtB2_6ReadAt13read_exact_at
	.literal .LCPI3_2, 1431257943
	.literal .LCPI3_3, 825250894
	.literal .LCPI3_4, 2844714
	.literal .LCPI3_5, 3080
	.literal .LCPI3_6, 3064
	.literal .LCPI3_7, 3056
	.literal .LCPI3_8, 3084
	.literal .LCPI3_9, 3076
	.literal .LCPI3_10, 3068
	.literal .LCPI3_11, 3060
	.literal .LCPI3_12, 4704
	.literal .LCPI3_13, 4708
	.literal .LCPI3_14, 4712
	.literal .LCPI3_15, 4716
	.literal .LCPI3_16, 4720
	.literal .LCPI3_17, 4724
	.literal .LCPI3_18, 4728
	.literal .LCPI3_19, 4732
	.literal .LCPI3_20, memcpy
	.literal .LCPI3_21, memcpy
	.literal .LCPI3_22, 7604
	.literal .LCPI3_23, 7605
	.literal .LCPI3_24, 4952
	.literal .LCPI3_25, 7607
	.literal .LCPI3_26, 7596
	.literal .LCPI3_27, 7608
	.literal .LCPI3_28, memcpy
	.literal .LCPI3_29, memcpy
	.literal .LCPI3_30, _RNvMs0_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB5_9Resources5draws
	.literal .LCPI3_31, memcpy
	.literal .LCPI3_32, memcpy
	.literal .LCPI3_33, 217156
	.literal .LCPI3_34, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation7numbersNtB4_10NumberText4text
	.literal .LCPI3_35, _RNvMs0_NtCs9Mx6SmzW0h0_12wanted_round14countup_assetsNtB5_7Measure4show
	.literal .LCPI3_36, __nedf2
	.literal .LCPI3_37, 2147483647
	.literal .LCPI3_38, 2139095039
	.literal .LCPI3_39, __nedf2
	.literal .LCPI3_40, 0
	.literal .LCPI3_41, -8388608
	.literal .LCPI3_42, 2130706432
	.literal .LCPI3_43, 8388607
	.literal .LCPI3_44, 2139095040
	.literal .LCPI3_45, 1065353216
	.literal .LCPI3_46, 2720
	.literal .LCPI3_47, 1069673865
	.literal .LCPI3_48, 1068238413
	.literal .LCPI3_49, -660764199
	.literal .LCPI3_50, 832562891
	.literal .LCPI3_51, -1078691103
	.literal .LCPI3_52, -1080788255
	.literal .LCPI3_53, 1287568416
	.literal .LCPI3_54, 1202590843
	.literal .LCPI3_55, _RNvNtCs9Mx6SmzW0h0_12wanted_round14countup_assets5glyph
	.literal .LCPI3_56, __floatunsidf
	.literal .LCPI3_57, 1063256064
	.literal .LCPI3_58, __muldf3
	.literal .LCPI3_59, 1717986918
	.literal .LCPI3_60, 1072064102
	.literal .LCPI3_61, __muldf3
	.literal .LCPI3_62, 1071644672
	.literal .LCPI3_63, __muldf3
	.literal .LCPI3_64, __adddf3
	.literal .LCPI3_65, __truncdfsf2
	.literal .LCPI3_66, __truncdfsf2
	.literal .LCPI3_67, __divsf3
	.literal .LCPI3_68, 65535
	.literal .LCPI3_69, __floatunsidf
	.literal .LCPI3_70, __muldf3
	.literal .LCPI3_71, __muldf3
	.literal .LCPI3_72, __truncdfsf2
	.literal .LCPI3_73, __divsf3
	.literal .LCPI3_74, 897988541
	.literal .LCPI3_75, 1056964608
	.literal .LCPI3_76, 1232348160
	.literal .LCPI3_77, -822083584
	.literal .LCPI3_78, -2147483648
	.literal .LCPI3_79, 1325400063
	.literal .LCPI3_80, __divsf3
	.literal .LCPI3_81, -1090519040
	.literal .LCPI3_82, _RINvNtCs9Mx6SmzW0h0_12wanted_round14countup_assets12read_or_zeroNtNtB4_11body_player11SliceReaderECs3D6oIsrT79z_24wanted_text_xtensa_check
	.literal .LCPI3_83, _RINvNtCs9Mx6SmzW0h0_12wanted_round14countup_assets12read_or_zeroNtNtB4_11body_player11SliceReaderECs3D6oIsrT79z_24wanted_text_xtensa_check
	.literal .LCPI3_84, __divsf3
	.literal .LCPI3_85, .Lanon.fdf108cebf9bbcd88041d600770dd916.2
	.literal .LCPI3_86, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI3_87, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI3_88, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI3_89, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI3_90, 1199440128
	.literal .LCPI3_91, __divsf3
	.literal .LCPI3_92, .Lanon.fdf108cebf9bbcd88041d600770dd916.1
	.literal .LCPI3_93, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI3_94, _RNvNtCs9Mx6SmzW0h0_12wanted_round14countup_assets4over
	.literal .LCPI3_95, __adddf3
	.literal .LCPI3_96, __adddf3
	.literal .LCPI3_97, __adddf3
	.literal .LCPI3_98, _RNvNtCs9Mx6SmzW0h0_12wanted_round14countup_assets5glyph
	.literal .LCPI3_99, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation7numbersNtB4_10NumberText4text
	.section	.text.wanted_resources_bytes,"ax",@progbits
	.section	.text.wanted_resources_draw,"ax",@progbits
	.global	wanted_resources_draw
	.p2align	2
	.type	wanted_resources_draw,@function
wanted_resources_draw:
	entry	a1, 944
	s32i	a5, a1, 268
	s32i	a7, a1, 652
	s32i	a6, a1, 648
	movi	a8, 280
	add.n	a8, a1, a8
	addi	a6, a8, 0
	movi.n	a5, 0
	movi.n	a7, 64
	l32r	a8, .LCPI3_0
	mov.n	a10, a6
	mov.n	a11, a5
	mov.n	a12, a7
	callx8	a8
	movi	a8, 648
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI3_1
	mov.n	a11, a5
	mov.n	a12, a6
	mov.n	a13, a7
	callx8	a8
	beqz	a10, .LBB3_1
	j	.LBB3_246
.LBB3_1:
	l32i	a8, a1, 284
	l32i	a9, a1, 280
	l32r	a10, .LCPI3_2
	xor	a9, a9, a10
	l32r	a10, .LCPI3_3
	xor	a8, a8, a10
	or	a8, a9, a8
	beqz	a8, .LBB3_2
	j	.LBB3_246
.LBB3_2:
	l16ui	a8, a1, 288
	beqi	a8, 1, .LBB3_3
	j	.LBB3_246
.LBB3_3:
	movi.n	a8, 26
	l16ui	a9, a1, 290
	beq	a9, a8, .LBB3_4
	j	.LBB3_246
.LBB3_4:
	l32i	a8, a1, 292
	l32r	a9, .LCPI3_4
	beq	a8, a9, .LBB3_5
	j	.LBB3_246
.LBB3_5:
	l32i	a8, a1, 652
	l32r	a9, .LCPI3_4
	beq	a8, a9, .LBB3_6
	j	.LBB3_246
.LBB3_6:
	s32i	a2, a1, 260
	s32i	a4, a1, 264
	l32i	a8, a1, 648
	l32r	a9, .LCPI3_4
	s32i	a9, a1, 276
	s32i	a8, a1, 272
	l32r	a8, .LCPI3_5
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 672
	addmi	a8, a3, 3072
	l32i.n	a8, a8, 0
	s32i	a8, a1, 664
	l32r	a8, .LCPI3_6
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 656
	l32r	a8, .LCPI3_7
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 648
	l32r	a8, .LCPI3_8
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 676
	l32r	a8, .LCPI3_9
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 668
	l32r	a8, .LCPI3_10
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 660
	l32r	a8, .LCPI3_11
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 652
	l32r	a8, .LCPI3_12
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 680
	l32r	a8, .LCPI3_13
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 684
	l32r	a8, .LCPI3_14
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 688
	l32r	a8, .LCPI3_15
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 692
	l32r	a8, .LCPI3_16
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 696
	l32r	a8, .LCPI3_17
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 700
	l32r	a8, .LCPI3_18
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 704
	l32r	a8, .LCPI3_19
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 708
	movi	a8, 352
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 256
	movi	a8, 408
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 252
	movi	a8, 1256
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 248
	movi	a8, 1260
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 244
	movi	a8, 128
	movi	a9, 280
	add.n	a9, a1, a9
	addi	a2, a9, 0
	add.n	a10, a2, a8
	movi	a8, 416
	add.n	a11, a3, a8
	l32i	a8, a3, 304
	s32i	a8, a1, 240
	l32i	a8, a3, 308
	s32i	a8, a1, 236
	l32i	a8, a3, 320
	s32i	a8, a1, 232
	l32i	a8, a3, 324
	s32i	a8, a1, 228
	l32i	a8, a3, 312
	s32i	a8, a1, 224
	l32i	a8, a3, 316
	s32i	a8, a1, 220
	l32i	a8, a3, 360
	s32i	a8, a1, 216
	l32i	a8, a3, 364
	s32i	a8, a1, 212
	l32i	a8, a3, 376
	s32i	a8, a1, 208
	l32i	a8, a3, 380
	s32i	a8, a1, 204
	l32i	a8, a3, 368
	s32i	a8, a1, 200
	l32i	a8, a3, 372
	s32i	a8, a1, 192
	movi.n	a12, 48
	l32r	a8, .LCPI3_20
	callx8	a8
	movi	a8, 464
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 188
	movi	a8, 471
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	movi	a9, 542
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi	a8, 469
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	movi	a9, 470
	add.n	a9, a3, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	or	a8, a9, a8
	movi	a9, 540
	add.n	a9, a1, a9
	s16i	a8, a9, 0
	movi	a8, 465
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	movi	a9, 466
	s32i	a9, a1, 156
	add.n	a9, a3, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	or	a8, a9, a8
	movi	a9, 467
	add.n	a9, a3, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 16
	movi	a10, 468
	add.n	a10, a3, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 24
	or	a9, a10, a9
	or	a8, a9, a8
	s32i	a8, a1, 536
	movi	a8, 1430
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 196
	movi	a8, 560
	add.n	a11, a3, a8
	l32i	a7, a3, 704
	l32i	a4, a3, 708
	movi	a8, 536
	add.n	a8, a1, a8
	addi	a8, a8, 0
	s32i	a8, a1, 184
	addi.n	a10, a8, 7
	movi.n	a12, 56
	l32r	a8, .LCPI3_21
	s32i	a12, a1, 160
	callx8	a8
	l32r	a8, .LCPI3_22
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 180
	l32r	a8, .LCPI3_23
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 176
	l32r	a8, .LCPI3_24
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 172
	l32r	a8, .LCPI3_25
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 168
	l32r	a8, .LCPI3_26
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 164
	l32r	a8, .LCPI3_27
	add.n	a8, a3, a8
	l8ui	a3, a8, 0
	movi	a8, 648
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 64
	l32r	a8, .LCPI3_28
	mov.n	a6, a2
	mov.n	a10, a2
	callx8	a8
	l32i	a10, a1, 188
	s32i	a4, a1, 404
	s32i	a7, a1, 400
	l32i	a8, a1, 192
	s32i	a8, a1, 396
	l32i	a8, a1, 200
	s32i	a8, a1, 392
	l32i	a8, a1, 204
	s32i	a8, a1, 388
	l32i	a8, a1, 208
	s32i	a8, a1, 384
	l32i	a8, a1, 212
	s32i	a8, a1, 380
	l32i	a8, a1, 216
	s32i	a8, a1, 376
	l32i	a8, a1, 220
	s32i	a8, a1, 364
	l32i	a8, a1, 224
	s32i	a8, a1, 360
	l32i	a8, a1, 228
	s32i	a8, a1, 356
	l32i	a8, a1, 232
	s32i	a8, a1, 352
	l32i	a8, a1, 236
	s32i	a8, a1, 348
	l32i	a8, a1, 240
	s32i	a8, a1, 344
	l32i	a8, a1, 244
	s32i	a8, a1, 372
	l32i	a8, a1, 248
	s32i	a8, a1, 368
	movi.n	a7, 1
	and	a9, a3, a7
	mov.n	a8, a10
	bne	a9, a5, .LBB3_8
	mov.n	a8, a7
.LBB3_8:
	l32i	a9, a1, 164
	bne	a9, a5, .LBB3_10
	mov.n	a8, a10
.LBB3_10:
	movi	a9, 456
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi	a8, 177
	add.n	a10, a6, a8
	movi.n	a12, 63
	l32r	a8, .LCPI3_29
	l32i	a11, a1, 184
	callx8	a8
	l32i	a8, a1, 168
	movi	a9, 532
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	l32i	a8, a1, 172
	movi	a9, 531
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	l32i	a8, a1, 176
	movi	a9, 530
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	l32i	a8, a1, 180
	movi	a9, 529
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi	a8, 528
	add.n	a8, a1, a8
	s8i	a3, a8, 0
	movi.n	a8, 12
	l32i	a13, a1, 264
	l32i	a9, a1, 196
	beq	a9, a8, .LBB3_12
	mov.n	a7, a5
.LBB3_12:
	movi	a8, 522
	add.n	a8, a1, a8
	s8i	a7, a8, 0
	l32i	a8, a1, 252
	movi	a9, 521
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	l32i	a8, a1, 256
	movi	a9, 520
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi	a8, 536
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI3_30
	l32i	a11, a1, 260
	mov.n	a12, a6
	l32i	a14, a1, 268
	callx8	a8
	movi	a8, 588
	add.n	a8, a1, a8
	l8ui	a7, a8, 0
	movi	a2, 255
	bne	a7, a2, .LBB3_13
	j	.LBB3_246
.LBB3_13:
	l32i	a3, a1, 948
	movi.n	a8, 2
	movi	a9, 536
	add.n	a9, a1, a9
	addi	a6, a9, 0
	s32i	a8, a1, 268
	or	a11, a6, a8
	movi	a8, 536
	add.n	a8, a1, a8
	l16ui	a5, a8, 0
	movi	a8, 648
	add.n	a8, a1, a8
	addi	a4, a8, 0
	addi	a10, a4, 18
	movi.n	a12, 50
	l32r	a8, .LCPI3_31
	callx8	a8
	addi	a10, a4, 69
	addi	a11, a6, 53
	movi.n	a12, 59
	l32r	a8, .LCPI3_32
	callx8	a8
	movi	a8, 716
	add.n	a8, a1, a8
	s8i	a7, a8, 0
	movi	a8, 664
	add.n	a8, a1, a8
	s16i	a5, a8, 0
	l32r	a8, .LCPI3_33
	s32i	a3, a1, 192
	bgeu	a3, a8, .LBB3_18
	beqi	a7, 2, .LBB3_15
	j	.LBB3_247
.LBB3_15:
	movi	a8, 772
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	beqi	a8, 2, .LBB3_17
	beq	a8, a2, .LBB3_17
	j	.LBB3_248
.LBB3_17:
	movi.n	a2, 1
	retw.n
.LBB3_18:
	l32i	a3, a1, 956
	l32i	a5, a1, 952
	l32i	a10, a1, 944
	movi	a8, -1864
	add.n	a8, a3, a8
	s32i	a8, a1, 148
	movi	a8, 1864
	add.n	a8, a5, a8
	s32i	a8, a1, 144
	movi	a8, 932
	s32i	a8, a1, 168
	add.n	a4, a5, a8
	movi	a8, 648
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi	a11, a8, 36
	movi.n	a9, 0
.LBB3_19:
	l32i	a8, a1, 160
	mull	a8, a9, a8
	add.n	a8, a11, a8
	mov.n	a7, a9
.LBB3_20:
	l8ui	a9, a8, 32
	bnei	a9, 2, .LBB3_22
	addi.n	a7, a7, 1
	addi	a8, a8, 56
	bnei	a7, 2, .LBB3_20
	j	.LBB3_17
.LBB3_22:
	beq	a9, a2, .LBB3_17
	s32i	a11, a1, 68
	s32i	a10, a1, 76
	lsi	f8, a8, 16
	ssi	f8, a1, 244
	lsi	f8, a8, 12
	ssi	f8, a1, 172
	lsi	f8, a8, 8
	ssi	f8, a1, 176
	lsi	f8, a8, 4
	ssi	f8, a1, 180
	l8ui	a9, a8, 0
	s32i	a9, a1, 224
	addi	a9, a8, -4
	lsi	f8, a9, 0
	ssi	f8, a1, 120
	addi	a9, a8, -8
	lsi	f8, a9, 0
	ssi	f8, a1, 124
	addi	a9, a8, -12
	lsi	f8, a9, 0
	ssi	f8, a1, 132
	addi	a9, a8, -16
	lsi	f8, a9, 0
	ssi	f8, a1, 152
	addi	a9, a8, -20
	lsi	f8, a9, 0
	ssi	f8, a1, 104
	l32i.n	a6, a8, 28
	l32r	a8, .LCPI3_34
	mov.n	a10, a6
	callx8	a8
	mov.n	a9, a10
	mov.n	a14, a11
	l8ui	a8, a6, 120
	bnei	a8, 2, .LBB3_24
	j	.LBB3_246
.LBB3_24:
	s32i	a3, a1, 96
	s32i	a2, a1, 140
	l16ui	a10, a6, 92
	s32i	a10, a1, 220
	l16ui	a10, a6, 94
	s32i	a10, a1, 212
	l16ui	a10, a6, 88
	s32i	a10, a1, 216
	l16ui	a10, a6, 90
	s32i	a10, a1, 208
	l16ui	a10, a6, 84
	s32i	a10, a1, 240
	l16ui	a10, a6, 86
	s32i	a10, a1, 232
	l16ui	a10, a6, 80
	s32i	a10, a1, 236
	l16ui	a10, a6, 82
	s32i	a10, a1, 228
	l16ui	a10, a6, 78
	s32i	a10, a1, 252
	l8ui	a10, a6, 72
	s32i	a10, a1, 248
	l8ui	a10, a6, 73
	s32i	a10, a1, 256
	l16ui	a2, a6, 74
	l16ui	a6, a6, 76
	movi.n	a3, 0
	s32i	a3, a1, 892
	s32i	a3, a1, 888
	movi.n	a10, 1
	s32i	a8, a1, 128
	s32i	a10, a1, 264
	and	a12, a8, a10
	movi	a8, 536
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 888
	add.n	a8, a1, a8
	addi	a11, a8, 0
	l32r	a8, .LCPI3_35
	s32i	a9, a1, 72
	mov.n	a13, a9
	s32i	a14, a1, 260
	mov.n	a15, a3
	callx8	a8
	movi	a8, 584
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	bnei	a8, 2, .LBB3_25
	j	.LBB3_246
.LBB3_25:
	_slli	a8, a6, 16
	or	a8, a8, a2
	movi.n	a9, 16
	ssl	a9
	l32i	a9, a1, 252
	src	a13, a9, a8
	l32i	a2, a1, 140
	l32i	a9, a1, 248
	and	a9, a9, a2
	_slli	a8, a8, 16
	or	a8, a8, a9
	l32i	a9, a1, 256
	and	a9, a9, a2
	_slli	a9, a9, 8
	or	a12, a8, a9
	l32i	a10, a1, 536
	l32i	a11, a1, 540
	l32r	a8, .LCPI3_36
	callx8	a8
	lsi	f8, a1, 104
	rfr	a8, f8
	l32r	a9, .LCPI3_37
	and	a8, a8, a9
	l32r	a9, .LCPI3_38
	l32i	a6, a1, 264
	blt	a9, a8, .LBB3_27
	mov.n	a6, a3
.LBB3_27:
	l32i	a3, a1, 96
	beqz	a10, .LBB3_28
	j	.LBB3_246
.LBB3_28:
	l32i	a8, a1, 232
	_slli	a8, a8, 16
	l32i	a9, a1, 240
	or	a13, a8, a9
	l32i	a8, a1, 228
	_slli	a8, a8, 16
	l32i	a9, a1, 236
	or	a12, a8, a9
	l32i	a11, a1, 548
	l32i	a10, a1, 544
	l32r	a8, .LCPI3_39
	callx8	a8
	beqz	a10, .LBB3_29
	j	.LBB3_246
.LBB3_29:
	movi.n	a8, 1
	and	a9, a6, a8
	beqz	a9, .LBB3_30
	j	.LBB3_246
.LBB3_30:
	lsi	f8, a1, 124
	rfr	a10, f8
	l32r	a9, .LCPI3_37
	and	a13, a10, a9
	movi.n	a12, 0
	l32r	a11, .LCPI3_38
	mov.n	a10, a8
	bge	a11, a13, .LBB3_33
	lsi	f8, a1, 132
	rfr	a13, f8
	and	a13, a13, a9
	bge	a11, a13, .LBB3_34
.LBB3_32:
	lsi	f8, a1, 152
	rfr	a12, f8
	and	a9, a12, a9
	bge	a11, a9, .LBB3_35
	j	.LBB3_246
.LBB3_33:
	mov.n	a10, a12
	lsi	f8, a1, 132
	rfr	a13, f8
	and	a13, a13, a9
	blt	a11, a13, .LBB3_32
.LBB3_34:
	mov.n	a8, a12
	lsi	f8, a1, 152
	rfr	a12, f8
	and	a9, a12, a9
	bge	a11, a9, .LBB3_35
	j	.LBB3_246
.LBB3_35:
	movi.n	a9, 1
	and	a8, a8, a9
	beqz	a8, .LBB3_36
	j	.LBB3_246
.LBB3_36:
	and	a8, a10, a9
	beqz	a8, .LBB3_37
	j	.LBB3_246
.LBB3_37:
	lsi	f8, a1, 120
	rfr	a8, f8
	l32r	a10, .LCPI3_37
	and	a8, a8, a10
	l32r	a10, .LCPI3_38
	blt	a10, a8, .LBB3_39
	movi.n	a9, 0
.LBB3_39:
	l32r	a8, .LCPI3_40
	wfr	f9, a8
	lsi	f8, a1, 120
	oeq.s	b0, f8, f9
	bf	b0, .LBB3_40
	j	.LBB3_246
.LBB3_40:
	lsi	f8, a1, 124
	oeq.s	b0, f8, f9
	bf	b0, .LBB3_41
	j	.LBB3_246
.LBB3_41:
	lsi	f8, a1, 132
	ole.s	b0, f8, f9
	bf	b0, .LBB3_42
	j	.LBB3_246
.LBB3_42:
	movi.n	a8, 1
	and	a9, a9, a8
	beqz	a9, .LBB3_43
	j	.LBB3_246
.LBB3_43:
	lsi	f8, a1, 180
	rfr	a11, f8
	movi.n	a10, 0
	mov.n	a9, a8
	blt	a11, a10, .LBB3_45
	mov.n	a9, a10
.LBB3_45:
	l32r	a12, .LCPI3_37
	and	a11, a11, a12
	l32r	a12, .LCPI3_41
	add.n	a13, a11, a12
	l32r	a14, .LCPI3_42
	mov.n	a12, a8
	bltu	a13, a14, .LBB3_46
	j	.LBB3_88
.LBB3_46:
	addi.n	a14, a11, -1
	l32r	a15, .LCPI3_43
	mov.n	a13, a8
	bltu	a14, a15, .LBB3_47
	j	.LBB3_89
.LBB3_47:
	l32r	a15, .LCPI3_44
	mov.n	a14, a8
	beq	a11, a15, .LBB3_48
	j	.LBB3_90
.LBB3_48:
	blt	a15, a11, .LBB3_50
.LBB3_49:
	mov.n	a8, a10
.LBB3_50:
	and	a10, a12, a9
	and	a9, a13, a9
	or	a9, a9, a14
	or	a8, a9, a8
	or	a8, a8, a10
	beqz	a8, .LBB3_51
	j	.LBB3_246
.LBB3_51:
	lsi	f8, a1, 176
	rfr	a11, f8
	movi.n	a8, 1
	movi.n	a10, 0
	mov.n	a9, a8
	blt	a11, a10, .LBB3_53
	mov.n	a9, a10
.LBB3_53:
	l32r	a12, .LCPI3_37
	and	a11, a11, a12
	l32r	a12, .LCPI3_41
	add.n	a13, a11, a12
	l32r	a14, .LCPI3_42
	mov.n	a12, a8
	bltu	a13, a14, .LBB3_54
	j	.LBB3_91
.LBB3_54:
	addi.n	a14, a11, -1
	l32r	a15, .LCPI3_43
	mov.n	a13, a8
	bltu	a14, a15, .LBB3_55
	j	.LBB3_92
.LBB3_55:
	l32r	a15, .LCPI3_44
	mov.n	a14, a8
	beq	a11, a15, .LBB3_56
	j	.LBB3_93
.LBB3_56:
	blt	a15, a11, .LBB3_58
.LBB3_57:
	mov.n	a8, a10
.LBB3_58:
	and	a10, a12, a9
	and	a9, a13, a9
	or	a9, a9, a14
	or	a8, a9, a8
	or	a8, a8, a10
	beqz	a8, .LBB3_59
	j	.LBB3_246
.LBB3_59:
	lsi	f8, a1, 172
	rfr	a11, f8
	movi.n	a8, 1
	movi.n	a10, 0
	mov.n	a9, a8
	blt	a11, a10, .LBB3_61
	mov.n	a9, a10
.LBB3_61:
	l32r	a12, .LCPI3_37
	and	a11, a11, a12
	l32r	a12, .LCPI3_41
	add.n	a13, a11, a12
	l32r	a14, .LCPI3_42
	mov.n	a12, a8
	bltu	a13, a14, .LBB3_62
	j	.LBB3_94
.LBB3_62:
	addi.n	a14, a11, -1
	l32r	a15, .LCPI3_43
	mov.n	a13, a8
	bltu	a14, a15, .LBB3_63
	j	.LBB3_95
.LBB3_63:
	l32r	a15, .LCPI3_44
	mov.n	a14, a8
	beq	a11, a15, .LBB3_64
	j	.LBB3_96
.LBB3_64:
	blt	a15, a11, .LBB3_66
.LBB3_65:
	mov.n	a8, a10
.LBB3_66:
	and	a10, a12, a9
	and	a9, a13, a9
	or	a9, a9, a14
	or	a8, a9, a8
	or	a8, a8, a10
	beqz	a8, .LBB3_67
	j	.LBB3_246
.LBB3_67:
	lsi	f8, a1, 244
	rfr	a11, f8
	movi.n	a8, 1
	movi.n	a10, 0
	mov.n	a9, a8
	blt	a11, a10, .LBB3_69
	mov.n	a9, a10
.LBB3_69:
	l32r	a12, .LCPI3_37
	and	a11, a11, a12
	l32r	a12, .LCPI3_41
	add.n	a13, a11, a12
	l32r	a14, .LCPI3_42
	mov.n	a12, a8
	bltu	a13, a14, .LBB3_70
	j	.LBB3_97
.LBB3_70:
	addi.n	a14, a11, -1
	l32r	a15, .LCPI3_43
	mov.n	a13, a8
	bltu	a14, a15, .LBB3_71
	j	.LBB3_98
.LBB3_71:
	l32r	a15, .LCPI3_44
	mov.n	a14, a8
	beq	a11, a15, .LBB3_72
	j	.LBB3_99
.LBB3_72:
	blt	a15, a11, .LBB3_74
.LBB3_73:
	mov.n	a8, a10
.LBB3_74:
	and	a10, a12, a9
	and	a9, a13, a9
	or	a9, a9, a14
	or	a8, a9, a8
	or	a8, a8, a10
	beqz	a8, .LBB3_75
	j	.LBB3_246
.LBB3_75:
	l32r	a8, .LCPI3_45
	wfr	f10, a8
	lsi	f8, a1, 244
	ssi	f10, a1, 228
	ule.s	b0, f8, f10
	bt	b0, .LBB3_76
	j	.LBB3_246
.LBB3_76:
	l32r	a8, .LCPI3_46
	bgeu	a3, a8, .LBB3_77
	j	.LBB3_246
.LBB3_77:
	movi.n	a10, 0
	s32i	a10, a1, 544
	s32i	a10, a1, 540
	s32i	a10, a1, 536
	l32i	a8, a1, 224
	and	a8, a8, a2
	l32i	a9, a1, 260
	beqz	a8, .LBB3_111
	lsi	f8, a1, 244
	oeq.s	b0, f8, f9
	bf	b0, .LBB3_79
	j	.LBB3_111
.LBB3_79:
	beqz	a9, .LBB3_111
	movi.n	a13, 1
	lsi	f8, a1, 176
	lsi	f10, a1, 228
	oeq.s	b0, f8, f10
	mov.n	a9, a13
	bt	b0, .LBB3_82
	mov.n	a9, a10
.LBB3_82:
	lsi	f8, a1, 180
	lsi	f10, a1, 228
	oeq.s	b0, f8, f10
	mov.n	a11, a13
	bt	b0, .LBB3_84
	mov.n	a11, a10
.LBB3_84:
	lsi	f8, a1, 172
	lsi	f10, a1, 228
	oeq.s	b0, f8, f10
	mov.n	a12, a13
	bt	b0, .LBB3_86
	mov.n	a12, a10
.LBB3_86:
	l32i	a14, a1, 128
	and	a13, a14, a13
	beq	a13, a10, .LBB3_87
	j	.LBB3_100
.LBB3_87:
	l32r	a14, .LCPI3_47
	j	.LBB3_101
.LBB3_88:
	mov.n	a12, a10
	addi.n	a14, a11, -1
	l32r	a15, .LCPI3_43
	mov.n	a13, a8
	bgeu	a14, a15, .LBB3_89
	j	.LBB3_47
.LBB3_89:
	mov.n	a13, a10
	l32r	a15, .LCPI3_44
	mov.n	a14, a8
	bne	a11, a15, .LBB3_90
	j	.LBB3_48
.LBB3_90:
	mov.n	a14, a10
	blt	a15, a11, .LBB3_260
	j	.LBB3_49
.LBB3_260:
	j	.LBB3_50
.LBB3_91:
	mov.n	a12, a10
	addi.n	a14, a11, -1
	l32r	a15, .LCPI3_43
	mov.n	a13, a8
	bgeu	a14, a15, .LBB3_92
	j	.LBB3_55
.LBB3_92:
	mov.n	a13, a10
	l32r	a15, .LCPI3_44
	mov.n	a14, a8
	bne	a11, a15, .LBB3_93
	j	.LBB3_56
.LBB3_93:
	mov.n	a14, a10
	blt	a15, a11, .LBB3_261
	j	.LBB3_57
.LBB3_261:
	j	.LBB3_58
.LBB3_94:
	mov.n	a12, a10
	addi.n	a14, a11, -1
	l32r	a15, .LCPI3_43
	mov.n	a13, a8
	bgeu	a14, a15, .LBB3_95
	j	.LBB3_63
.LBB3_95:
	mov.n	a13, a10
	l32r	a15, .LCPI3_44
	mov.n	a14, a8
	bne	a11, a15, .LBB3_96
	j	.LBB3_64
.LBB3_96:
	mov.n	a14, a10
	blt	a15, a11, .LBB3_262
	j	.LBB3_65
.LBB3_262:
	j	.LBB3_66
.LBB3_97:
	mov.n	a12, a10
	addi.n	a14, a11, -1
	l32r	a15, .LCPI3_43
	mov.n	a13, a8
	bgeu	a14, a15, .LBB3_98
	j	.LBB3_71
.LBB3_98:
	mov.n	a13, a10
	l32r	a15, .LCPI3_44
	mov.n	a14, a8
	bne	a11, a15, .LBB3_99
	j	.LBB3_72
.LBB3_99:
	mov.n	a14, a10
	blt	a15, a11, .LBB3_263
	j	.LBB3_73
.LBB3_263:
	j	.LBB3_74
.LBB3_100:
	l32r	a14, .LCPI3_48
.LBB3_101:
	s32i.n	a14, a1, 40
	bne	a13, a10, .LBB3_103
	l32r	a14, .LCPI3_49
	j	.LBB3_104
.LBB3_103:
	l32r	a14, .LCPI3_50
.LBB3_104:
	s32i.n	a14, a1, 36
	bne	a13, a10, .LBB3_106
	l32r	a10, .LCPI3_51
	j	.LBB3_107
.LBB3_106:
	l32r	a10, .LCPI3_52
.LBB3_107:
	s32i.n	a10, a1, 28
	lsi	f8, a1, 152
	abs.s	f8, f8
	l32r	a10, .LCPI3_53
	wfr	f10, a10
	ssi	f10, a1, 32
	ule.s	b0, f8, f10
	l32i	a13, a1, 72
	bt	b0, .LBB3_112
	l32i	a8, a1, 260
.LBB3_109:
	l8ui	a11, a13, 0
	beqi	a11, 32, .LBB3_110
	j	.LBB3_250
.LBB3_110:
	addi.n	a8, a8, -1
	addi.n	a13, a13, 1
	bnez	a8, .LBB3_109
.LBB3_111:
	addi.n	a9, a7, 1
	l32i	a10, a1, 76
	l32i	a11, a1, 68
	beqi	a7, 1, .LBB3_264
	j	.LBB3_19
.LBB3_264:
	j	.LBB3_17
.LBB3_112:
	l32i	a10, a1, 212
	_slli	a10, a10, 16
	l32i	a14, a1, 220
	or	a14, a10, a14
	l32i	a10, a1, 208
	_slli	a10, a10, 16
	l32i	a15, a1, 216
	or	a15, a10, a15
	l32i	a10, a1, 260
	add.n	a10, a13, a10
	s32i.n	a10, a1, 44
	and	a9, a11, a9
	and	a9, a9, a12
	s32i	a9, a1, 184
	ufloat.s	f8, a8, 0
	ssi	f8, a1, 200
	l32r	a8, .LCPI3_54
	s32i.n	a8, a1, 24
	ssi	f9, a1, 264
	j	.LBB3_114
.LBB3_113:
	l32r	a8, .LCPI3_97
	l32i.n	a10, a1, 36
	l32i.n	a11, a1, 40
	mov.n	a12, a15
	mov.n	a13, a14
	callx8	a8
	mov.n	a15, a10
	mov.n	a14, a11
	mov.n	a13, a6
	lsi	f9, a1, 264
	l32i.n	a8, a1, 44
	beq	a13, a8, .LBB3_111
.LBB3_114:
	l8ui	a11, a13, 0
	addi.n	a13, a13, 1
	mov.n	a6, a13
	beqi	a11, 32, .LBB3_113
	s32i.n	a15, a1, 56
	s32i.n	a14, a1, 60
	s32i	a6, a1, 72
	movi.n	a9, 1
	l32i	a8, a1, 128
	s32i	a9, a1, 260
	and	a10, a8, a9
	l32r	a8, .LCPI3_55
	s32i	a11, a1, 100
	callx8	a8
	mov.n	a3, a10
	bnez	a3, .LBB3_116
	j	.LBB3_246
.LBB3_116:
	l16ui	a2, a3, 8
	l32r	a8, .LCPI3_56
	mov.n	a10, a2
	callx8	a8
	movi.n	a6, 0
	l32r	a13, .LCPI3_57
	l32r	a8, .LCPI3_58
	mov.n	a12, a6
	callx8	a8
	l32r	a12, .LCPI3_59
	l32r	a13, .LCPI3_60
	l32r	a8, .LCPI3_61
	callx8	a8
	l32r	a13, .LCPI3_62
	l32r	a8, .LCPI3_63
	s32i.n	a10, a1, 52
	s32i.n	a11, a1, 48
	mov.n	a12, a6
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	l32r	a8, .LCPI3_64
	l32i.n	a10, a1, 56
	l32i.n	a11, a1, 60
	callx8	a8
	l32r	a8, .LCPI3_65
	callx8	a8
	wfr	f8, a10
	lsi	f9, a1, 132
	mul.s	f8, f9, f8
	lsi	f9, a1, 124
	mul.s	f8, f9, f8
	lsi	f9, a1, 104
	add.s	f8, f9, f8
	ssi	f8, a1, 216
	rfr	a8, f8
	l32r	a9, .LCPI3_37
	and	a8, a8, a9
	l32r	a9, .LCPI3_38
	bge	a9, a8, .LBB3_117
	j	.LBB3_246
.LBB3_117:
	lsi	f8, a1, 216
	abs.s	f8, f8
	lsi	f9, a1, 32
	ule.s	b0, f8, f9
	bt	b0, .LBB3_118
	j	.LBB3_246
.LBB3_118:
	l16ui	a6, a3, 10
	l32r	a8, .LCPI3_66
	l32i.n	a10, a1, 52
	l32i.n	a11, a1, 48
	callx8	a8
	wfr	f8, a10
	lsi	f9, a1, 132
	mul.s	f8, f9, f8
	lsi	f9, a1, 124
	mul.s	f8, f9, f8
	rfr	a10, f8
	ufloat.s	f8, a2, 0
	ssi	f8, a1, 256
	rfr	a11, f8
	l32r	a8, .LCPI3_67
	callx8	a8
	s32i	a10, a1, 204
	l32r	a8, .LCPI3_68
	s32i	a6, a1, 92
	and	a6, a6, a8
	l32r	a8, .LCPI3_69
	mov.n	a10, a6
	callx8	a8
	movi.n	a3, 0
	l32r	a13, .LCPI3_57
	l32r	a8, .LCPI3_70
	mov.n	a12, a3
	callx8	a8
	l32r	a12, .LCPI3_59
	l32r	a13, .LCPI3_60
	l32r	a8, .LCPI3_71
	callx8	a8
	l32r	a8, .LCPI3_72
	callx8	a8
	ufloat.s	f8, a6, 0
	ssi	f8, a1, 252
	rfr	a11, f8
	wfr	f8, a10
	lsi	f9, a1, 132
	mul.s	f8, f9, f8
	lsi	f9, a1, 120
	mul.s	f8, f9, f8
	rfr	a10, f8
	l32r	a8, .LCPI3_73
	callx8	a8
	lsi	f13, a1, 252
	lsi	f12, a1, 256
	s32i	a10, a1, 112
	l32r	a8, .LCPI3_37
	l32i	a9, a1, 204
	and	a8, a9, a8
	l32r	a9, .LCPI3_38
	bge	a9, a8, .LBB3_119
	j	.LBB3_246
.LBB3_119:
	l32i	a9, a1, 112
	wfr	f9, a9
	l32r	a8, .LCPI3_37
	and	a8, a9, a8
	l32r	a9, .LCPI3_38
	blt	a9, a8, .LBB3_121
	s32i	a3, a1, 260
.LBB3_121:
	l32r	a8, .LCPI3_74
	wfr	f10, a8
	abs.s	f8, f9
	olt.s	b0, f8, f10
	bf	b0, .LBB3_122
	j	.LBB3_246
.LBB3_122:
	l32i	a8, a1, 204
	wfr	f8, a8
	abs.s	f11, f8
	olt.s	b0, f11, f10
	bf	b0, .LBB3_123
	j	.LBB3_246
.LBB3_123:
	movi.n	a8, 1
	l32i	a9, a1, 260
	and	a9, a9, a8
	bnez	a9, .LBB3_246
	l32r	a9, .LCPI3_75
	wfr	f10, a9
	mul.s	f8, f8, f12
	abs.s	f8, f8
	ssi	f10, a1, 232
	mul.s	f8, f8, f10
	l32r	a9, .LCPI3_44
	wfr	f10, a9
	ueq.s	b0, f8, f10
	bf	b0, .LBB3_125
	j	.LBB3_246
.LBB3_125:
	mul.s	f9, f9, f13
	abs.s	f9, f9
	lsi	f11, a1, 232
	mul.s	f9, f9, f11
	l32r	a9, .LCPI3_76
	wfr	f11, a9
	ule.s	b0, f9, f11
	bt	b0, .LBB3_126
	j	.LBB3_246
.LBB3_126:
	ule.s	b0, f8, f11
	bt	b0, .LBB3_127
	j	.LBB3_246
.LBB3_127:
	ueq.s	b0, f9, f10
	bf	b0, .LBB3_128
	j	.LBB3_246
.LBB3_128:
	lsi	f10, a1, 152
	sub.s	f10, f10, f9
	l32r	a9, .LCPI3_77
	wfr	f11, a9
	l32r	a10, .LCPI3_78
	ssi	f11, a1, 240
	ult.s	b0, f10, f11
	mov.n	a9, a10
	bt	b0, .LBB3_130
	trunc.s	a9, f10, 0
.LBB3_130:
	l32r	a11, .LCPI3_79
	wfr	f11, a11
	l32r	a12, .LCPI3_37
	ssi	f11, a1, 236
	ule.s	b0, f10, f11
	mov.n	a13, a12
	bf	b0, .LBB3_131
	j	.LBB3_236
.LBB3_131:
	movi.n	a9, 0
	un.s	b0, f10, f10
	mov.n	a11, a9
	bt	b0, .LBB3_132
	j	.LBB3_237
.LBB3_132:
	float.s	f11, a11, 0
	olt.s	b0, f10, f11
	mov.n	a13, a8
	bt	b0, .LBB3_134
.LBB3_133:
	mov.n	a13, a9
.LBB3_134:
	lsi	f10, a1, 152
	add.s	f9, f10, f9
	lsi	f10, a1, 240
	ult.s	b0, f9, f10
	mov.n	a14, a10
	bt	b0, .LBB3_135
	j	.LBB3_238
.LBB3_135:
	lsi	f10, a1, 236
	ule.s	b0, f9, f10
	mov.n	a15, a12
	bf	b0, .LBB3_136
	j	.LBB3_239
.LBB3_136:
	un.s	b0, f9, f9
	mov.n	a14, a9
	bt	b0, .LBB3_137
	j	.LBB3_240
.LBB3_137:
	float.s	f10, a14, 0
	ule.s	b0, f9, f10
	mov.n	a15, a8
	bf	b0, .LBB3_139
.LBB3_138:
	mov.n	a15, a9
.LBB3_139:
	lsi	f9, a1, 216
	add.s	f9, f9, f8
	lsi	f10, a1, 240
	ult.s	b0, f9, f10
	mov.n	a6, a10
	bt	b0, .LBB3_141
	trunc.s	a6, f9, 0
.LBB3_141:
	s32i	a15, a1, 260
	lsi	f10, a1, 236
	ule.s	b0, f9, f10
	mov.n	a3, a12
	bf	b0, .LBB3_142
	j	.LBB3_241
.LBB3_142:
	mov.n	a15, a13
	un.s	b0, f9, f9
	mov.n	a6, a9
	bt	b0, .LBB3_143
	j	.LBB3_242
.LBB3_143:
	float.s	f10, a6, 0
	ule.s	b0, f9, f10
	mov.n	a13, a8
	bf	b0, .LBB3_145
.LBB3_144:
	mov.n	a13, a9
.LBB3_145:
	lsi	f9, a1, 216
	sub.s	f8, f9, f8
	lsi	f9, a1, 240
	ult.s	b0, f8, f9
	bt	b0, .LBB3_146
	j	.LBB3_243
.LBB3_146:
	lsi	f9, a1, 236
	ule.s	b0, f8, f9
	bf	b0, .LBB3_147
	j	.LBB3_244
.LBB3_147:
	un.s	b0, f8, f8
	mov.n	a10, a9
	bt	b0, .LBB3_148
	j	.LBB3_245
.LBB3_148:
	float.s	f9, a10, 0
	olt.s	b0, f8, f9
	bt	b0, .LBB3_150
.LBB3_149:
	mov.n	a8, a9
.LBB3_150:
	sub	a11, a11, a15
	max	a3, a11, a9
	l32i	a11, a1, 260
	add.n	a11, a14, a11
	max	a11, a11, a9
	l32i	a12, a1, 156
	min	a11, a11, a12
	s32i	a11, a1, 88
	bltu	a3, a11, .LBB3_151
	j	.LBB3_235
.LBB3_151:
	add.n	a11, a6, a13
	max	a11, a11, a9
	l32i	a12, a1, 156
	min	a11, a11, a12
	s32i	a11, a1, 224
	sub	a8, a10, a8
	max	a8, a8, a9
	s32i	a8, a1, 80
	min	a9, a8, a12
	mull	a8, a3, a12
	s32i	a8, a1, 188
	lsi	f8, a1, 232
	mul.s	f9, f12, f8
	ssi	f9, a1, 196
	mul.s	f8, f13, f8
	ssi	f8, a1, 84
	l32i	a8, a1, 168
	mull	a8, a3, a8
	s32i	a9, a1, 64
	addx2	a8, a9, a8
	l32i	a9, a1, 76
	add.n	a8, a9, a8
	s32i	a8, a1, 164
	movi.n	a6, 0
	j	.LBB3_153
.LBB3_152:
	l32i	a3, a1, 136
	addi.n	a3, a3, 1
	l32i	a8, a1, 248
	s32i	a8, a1, 544
	l32i	a8, a1, 168
	l32i	a9, a1, 164
	add.n	a9, a9, a8
	s32i	a9, a1, 164
	l32i	a8, a1, 156
	l32i	a9, a1, 188
	add.n	a9, a9, a8
	s32i	a9, a1, 188
	movi.n	a6, 1
	l32i	a8, a1, 88
	bne	a3, a8, .LBB3_153
	j	.LBB3_235
.LBB3_153:
	ufloat.s	f8, a3, 0
	lsi	f9, a1, 232
	add.s	f8, f8, f9
	lsi	f9, a1, 152
	sub.s	f8, f8, f9
	rfr	a10, f8
	l32r	a8, .LCPI3_80
	l32i	a11, a1, 112
	callx8	a8
	wfr	f8, a10
	lsi	f9, a1, 84
	add.s	f8, f9, f8
	l32r	a8, .LCPI3_81
	wfr	f9, a8
	ssi	f9, a1, 220
	add.s	f9, f8, f9
	lsi	f8, a1, 240
	ult.s	b0, f9, f8
	bt	b0, .LBB3_155
	trunc.s	a8, f9, 0
	j	.LBB3_156
.LBB3_155:
	l32r	a8, .LCPI3_78
.LBB3_156:
	lsi	f8, a1, 236
	ule.s	b0, f9, f8
	bt	b0, .LBB3_158
	l32r	a8, .LCPI3_37
.LBB3_158:
	movi.n	a9, 0
	un.s	b0, f9, f9
	mov.n	a10, a9
	bt	b0, .LBB3_160
	mov.n	a10, a8
.LBB3_160:
	s32i	a3, a1, 136
	float.s	f8, a10, 0
	movi.n	a8, 1
	olt.s	b0, f9, f8
	mov.n	a11, a8
	bt	b0, .LBB3_162
	mov.n	a11, a9
.LBB3_162:
	sub	a3, a10, a11
	and	a8, a6, a8
	ssi	f9, a1, 260
	beqz	a8, .LBB3_164
	l32i	a8, a1, 108
	beq	a8, a3, .LBB3_165
.LBB3_164:
	movi	a8, 536
	add.n	a8, a1, a8
	addi	a8, a8, 0
	s32i.n	a8, a1, 12
	l32i	a8, a1, 148
	s32i.n	a8, a1, 8
	l32i	a8, a1, 144
	s32i.n	a8, a1, 4
	l32i	a8, a1, 168
	s32i.n	a8, a1, 0
	movi.n	a8, 1
	l32i	a9, a1, 128
	and	a11, a9, a8
	movi	a8, 272
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI3_82
	l32i	a12, a1, 100
	mov.n	a13, a3
	l32i	a14, a1, 92
	mov.n	a15, a5
	callx8	a8
	lsi	f9, a1, 260
	l32i	a8, a1, 140
	and	a8, a10, a8
	movi	a9, 254
	s32i	a3, a1, 108
	beq	a8, a9, .LBB3_165
	j	.LBB3_246
.LBB3_165:
	mov.n	a9, a6
	addi.n	a6, a3, 1
	l32i	a8, a1, 116
	beq	a8, a6, .LBB3_167
	movi.n	a8, 0
	j	.LBB3_168
.LBB3_167:
	movi.n	a8, 1
.LBB3_168:
	and	a8, a9, a8
	bnez	a8, .LBB3_170
	movi	a8, 536
	add.n	a8, a1, a8
	addi	a8, a8, 0
	s32i.n	a8, a1, 12
	l32i	a8, a1, 148
	s32i.n	a8, a1, 8
	l32i	a8, a1, 144
	s32i.n	a8, a1, 4
	l32i	a8, a1, 168
	s32i.n	a8, a1, 0
	movi.n	a8, 1
	l32i	a9, a1, 128
	and	a11, a9, a8
	movi	a8, 272
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI3_83
	l32i	a12, a1, 100
	mov.n	a13, a6
	l32i	a14, a1, 92
	mov.n	a15, a4
	callx8	a8
	lsi	f9, a1, 260
	l32i	a8, a1, 140
	and	a8, a10, a8
	movi	a9, 254
	s32i	a6, a1, 116
	beq	a8, a9, .LBB3_170
	j	.LBB3_246
.LBB3_170:
	l32i	a8, a1, 544
	s32i	a8, a1, 248
	l32i	a8, a1, 224
	l32i	a9, a1, 80
	bltu	a9, a8, .LBB3_171
	j	.LBB3_152
.LBB3_171:
	float.s	f8, a3, 0
	sub.s	f9, f9, f8
	lsi	f8, a1, 228
	ssi	f9, a1, 212
	sub.s	f8, f8, f9
	ssi	f8, a1, 208
	l32i	a3, a1, 164
	l32i	a6, a1, 64
	j	.LBB3_175
.LBB3_172:
	l32i	a8, a1, 188
	add.n	a10, a8, a6
	l32i	a8, a1, 192
	bltu	a10, a8, .LBB3_173
	j	.LBB3_259
.LBB3_173:
	l16ui	a10, a3, 0
	rfr	a12, f8
	movi	a8, 896
	add.n	a8, a1, a8
	addi	a11, a8, 0
	l32r	a8, .LCPI3_94
	callx8	a8
	s16i	a10, a3, 0
	l32i	a8, a1, 248
	addi.n	a8, a8, 1
	s32i	a8, a1, 248
.LBB3_174:
	addi.n	a6, a6, 1
	addi.n	a3, a3, 2
	l32i	a8, a1, 224
	bne	a8, a6, .LBB3_175
	j	.LBB3_152
.LBB3_175:
	ufloat.s	f8, a6, 0
	lsi	f9, a1, 232
	add.s	f8, f8, f9
	lsi	f9, a1, 216
	sub.s	f8, f8, f9
	rfr	a10, f8
	l32r	a8, .LCPI3_84
	l32i	a11, a1, 204
	callx8	a8
	wfr	f8, a10
	lsi	f9, a1, 196
	add.s	f8, f9, f8
	lsi	f9, a1, 220
	add.s	f8, f8, f9
	lsi	f9, a1, 240
	ult.s	b0, f8, f9
	bt	b0, .LBB3_177
	trunc.s	a8, f8, 0
	j	.LBB3_178
.LBB3_177:
	l32r	a8, .LCPI3_78
.LBB3_178:
	lsi	f9, a1, 236
	ule.s	b0, f8, f9
	lsi	f14, a1, 264
	lsi	f15, a1, 212
	lsi	f7, a1, 208
	bf	b0, .LBB3_185
	movi.n	a9, 0
	un.s	b0, f8, f8
	mov.n	a10, a9
	bf	b0, .LBB3_186
.LBB3_180:
	float.s	f9, a10, 0
	olt.s	b0, f8, f9
	bt	b0, .LBB3_187
.LBB3_181:
	sub	a9, a10, a9
	_slli	a10, a9, 2
	mov.s	f10, f14
	bltu	a9, a2, .LBB3_188
.LBB3_182:
	addi.n	a11, a9, 1
	_slli	a8, a11, 2
	mov.s	f11, f14
	bltu	a11, a2, .LBB3_190
.LBB3_183:
	mov.s	f12, f14
	bltu	a9, a2, .LBB3_192
.LBB3_184:
	mov.s	f13, f14
	bltu	a11, a2, .LBB3_194
	j	.LBB3_196
.LBB3_185:
	l32r	a8, .LCPI3_37
	movi.n	a9, 0
	un.s	b0, f8, f8
	mov.n	a10, a9
	bt	b0, .LBB3_180
.LBB3_186:
	mov.n	a10, a8
	float.s	f9, a10, 0
	olt.s	b0, f8, f9
	bf	b0, .LBB3_181
.LBB3_187:
	movi.n	a9, 1
	sub	a9, a10, a9
	_slli	a10, a9, 2
	mov.s	f10, f14
	bgeu	a9, a2, .LBB3_182
.LBB3_188:
	movi	a8, 232
	bgeu	a8, a9, .LBB3_189
	j	.LBB3_254
.LBB3_189:
	add.n	a8, a5, a10
	l8ui	a8, a8, 0
	ufloat.s	f10, a8, 0
	addi.n	a11, a9, 1
	_slli	a8, a11, 2
	mov.s	f11, f14
	bgeu	a11, a2, .LBB3_183
.LBB3_190:
	movi	a12, 232
	bgeu	a12, a11, .LBB3_191
	j	.LBB3_252
.LBB3_191:
	add.n	a12, a5, a8
	l8ui	a12, a12, 0
	ufloat.s	f11, a12, 0
	mov.s	f12, f14
	bgeu	a9, a2, .LBB3_184
.LBB3_192:
	movi	a12, 232
	bgeu	a12, a9, .LBB3_193
	j	.LBB3_256
.LBB3_193:
	add.n	a12, a4, a10
	l8ui	a12, a12, 0
	ufloat.s	f12, a12, 0
	mov.s	f13, f14
	bgeu	a11, a2, .LBB3_196
.LBB3_194:
	movi	a12, 232
	bgeu	a12, a11, .LBB3_195
	j	.LBB3_258
.LBB3_195:
	add.n	a12, a4, a8
	l8ui	a12, a12, 0
	ufloat.s	f13, a12, 0
.LBB3_196:
	float.s	f9, a9, 0
	sub.s	f8, f8, f9
	lsi	f9, a1, 228
	sub.s	f9, f9, f8
	mul.s	f13, f8, f13
	mul.s	f12, f9, f12
	add.s	f12, f12, f13
	mul.s	f12, f15, f12
	mul.s	f11, f8, f11
	mul.s	f10, f9, f10
	add.s	f10, f10, f11
	mul.s	f10, f7, f10
	add.s	f6, f10, f12
	ssi	f6, a1, 896
	mov.s	f10, f14
	bgeu	a9, a2, .LBB3_199
	movi.n	a12, 1
	or	a12, a10, a12
	movi	a13, 232
	bgeu	a13, a9, .LBB3_198
	j	.LBB3_253
.LBB3_198:
	add.n	a12, a5, a12
	l8ui	a12, a12, 0
	ufloat.s	f10, a12, 0
.LBB3_199:
	mov.s	f11, f14
	bgeu	a11, a2, .LBB3_202
	movi.n	a12, 1
	or	a12, a8, a12
	movi	a13, 232
	bgeu	a13, a11, .LBB3_201
	j	.LBB3_251
.LBB3_201:
	add.n	a12, a5, a12
	l8ui	a12, a12, 0
	ufloat.s	f11, a12, 0
.LBB3_202:
	mov.s	f12, f14
	bgeu	a9, a2, .LBB3_205
	movi.n	a12, 1
	or	a12, a10, a12
	movi	a13, 232
	bgeu	a13, a9, .LBB3_204
	j	.LBB3_255
.LBB3_204:
	add.n	a12, a4, a12
	l8ui	a12, a12, 0
	ufloat.s	f12, a12, 0
.LBB3_205:
	mov.s	f13, f14
	bgeu	a11, a2, .LBB3_208
	movi.n	a12, 1
	or	a12, a8, a12
	movi	a13, 232
	bgeu	a13, a11, .LBB3_207
	j	.LBB3_257
.LBB3_207:
	add.n	a12, a4, a12
	l8ui	a12, a12, 0
	ufloat.s	f13, a12, 0
.LBB3_208:
	mul.s	f13, f8, f13
	mul.s	f12, f9, f12
	add.s	f12, f12, f13
	mul.s	f12, f15, f12
	mul.s	f11, f8, f11
	mul.s	f10, f9, f10
	add.s	f10, f10, f11
	mul.s	f10, f7, f10
	add.s	f5, f10, f12
	ssi	f5, a1, 900
	mov.s	f10, f14
	bgeu	a9, a2, .LBB3_211
	l32i	a12, a1, 268
	or	a12, a10, a12
	movi	a13, 232
	bgeu	a13, a9, .LBB3_210
	j	.LBB3_253
.LBB3_210:
	add.n	a12, a5, a12
	l8ui	a12, a12, 0
	ufloat.s	f10, a12, 0
.LBB3_211:
	mov.s	f11, f14
	bgeu	a11, a2, .LBB3_214
	l32i	a12, a1, 268
	or	a12, a8, a12
	movi	a13, 232
	bgeu	a13, a11, .LBB3_213
	j	.LBB3_251
.LBB3_213:
	add.n	a12, a5, a12
	l8ui	a12, a12, 0
	ufloat.s	f11, a12, 0
.LBB3_214:
	mov.s	f12, f14
	bgeu	a9, a2, .LBB3_217
	l32i	a12, a1, 268
	or	a12, a10, a12
	movi	a13, 232
	bgeu	a13, a9, .LBB3_216
	j	.LBB3_255
.LBB3_216:
	add.n	a12, a4, a12
	l8ui	a12, a12, 0
	ufloat.s	f12, a12, 0
.LBB3_217:
	mov.s	f13, f14
	bgeu	a11, a2, .LBB3_220
	l32i	a12, a1, 268
	or	a12, a8, a12
	movi	a13, 232
	bgeu	a13, a11, .LBB3_219
	j	.LBB3_257
.LBB3_219:
	add.n	a12, a4, a12
	l8ui	a12, a12, 0
	ufloat.s	f13, a12, 0
.LBB3_220:
	mul.s	f13, f8, f13
	mul.s	f12, f9, f12
	add.s	f12, f12, f13
	mul.s	f12, f15, f12
	mul.s	f11, f8, f11
	mul.s	f10, f9, f10
	add.s	f10, f10, f11
	mul.s	f10, f7, f10
	add.s	f13, f10, f12
	ssi	f13, a1, 904
	mov.s	f10, f14
	bgeu	a9, a2, .LBB3_223
	movi.n	a12, 3
	or	a12, a10, a12
	movi	a13, 232
	bgeu	a13, a9, .LBB3_222
	j	.LBB3_253
.LBB3_222:
	add.n	a12, a5, a12
	l8ui	a12, a12, 0
	ufloat.s	f10, a12, 0
.LBB3_223:
	mov.s	f11, f14
	bgeu	a11, a2, .LBB3_226
	movi.n	a12, 3
	or	a12, a8, a12
	movi	a13, 232
	bgeu	a13, a11, .LBB3_225
	j	.LBB3_251
.LBB3_225:
	add.n	a12, a5, a12
	l8ui	a12, a12, 0
	ufloat.s	f11, a12, 0
.LBB3_226:
	mov.s	f12, f14
	bgeu	a9, a2, .LBB3_229
	movi.n	a12, 3
	or	a10, a10, a12
	movi	a12, 232
	bgeu	a12, a9, .LBB3_228
	j	.LBB3_256
.LBB3_228:
	add.n	a9, a4, a10
	l8ui	a9, a9, 0
	ufloat.s	f12, a9, 0
.LBB3_229:
	ssi	f13, a1, 252
	ssi	f5, a1, 256
	ssi	f6, a1, 260
	mov.s	f13, f14
	bgeu	a11, a2, .LBB3_232
	movi.n	a9, 3
	or	a8, a8, a9
	movi	a9, 232
	bgeu	a9, a11, .LBB3_231
	j	.LBB3_258
.LBB3_231:
	add.n	a8, a4, a8
	l8ui	a8, a8, 0
	ufloat.s	f13, a8, 0
.LBB3_232:
	mul.s	f13, f8, f13
	mul.s	f12, f9, f12
	add.s	f12, f12, f13
	mul.s	f12, f15, f12
	mul.s	f8, f8, f11
	mul.s	f9, f9, f10
	add.s	f8, f9, f8
	mul.s	f8, f7, f8
	add.s	f8, f8, f12
	ssi	f8, a1, 908
	lsi	f9, a1, 200
	mul.s	f8, f8, f9
	rfr	a10, f8
	l32r	a11, .LCPI3_90
	l32r	a8, .LCPI3_91
	callx8	a8
	wfr	f8, a10
	lsi	f9, a1, 244
	mul.s	f8, f9, f8
	lsi	f9, a1, 264
	ole.s	b0, f8, f9
	bf	b0, .LBB3_233
	j	.LBB3_174
.LBB3_233:
	movi.n	a8, 1
	l32i	a9, a1, 184
	and	a8, a9, a8
	bnez	a8, .LBB3_172
	lsi	f9, a1, 172
	lsi	f10, a1, 252
	mul.s	f9, f9, f10
	ssi	f9, a1, 904
	lsi	f9, a1, 176
	lsi	f10, a1, 256
	mul.s	f9, f9, f10
	ssi	f9, a1, 900
	lsi	f9, a1, 180
	lsi	f10, a1, 260
	mul.s	f9, f9, f10
	ssi	f9, a1, 896
	j	.LBB3_172
.LBB3_235:
	l32r	a8, .LCPI3_95
	l32i.n	a10, a1, 24
	l32i.n	a11, a1, 28
	l32i.n	a12, a1, 52
	l32i.n	a13, a1, 48
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	l32r	a8, .LCPI3_96
	l32i.n	a10, a1, 56
	l32i.n	a11, a1, 60
	callx8	a8
	mov.n	a15, a10
	mov.n	a14, a11
	l32i	a2, a1, 140
	l32i	a3, a1, 96
	l32i	a13, a1, 72
	lsi	f9, a1, 264
	l32i.n	a8, a1, 44
	beq	a13, a8, .LBB3_265
	j	.LBB3_114
.LBB3_265:
	j	.LBB3_111
.LBB3_236:
	mov.n	a13, a9
	movi.n	a9, 0
	un.s	b0, f10, f10
	mov.n	a11, a9
	bf	b0, .LBB3_237
	j	.LBB3_132
.LBB3_237:
	mov.n	a11, a13
	float.s	f11, a11, 0
	olt.s	b0, f10, f11
	mov.n	a13, a8
	bt	b0, .LBB3_266
	j	.LBB3_133
.LBB3_266:
	j	.LBB3_134
.LBB3_238:
	trunc.s	a14, f9, 0
	lsi	f10, a1, 236
	ule.s	b0, f9, f10
	mov.n	a15, a12
	bt	b0, .LBB3_239
	j	.LBB3_136
.LBB3_239:
	mov.n	a15, a14
	un.s	b0, f9, f9
	mov.n	a14, a9
	bf	b0, .LBB3_240
	j	.LBB3_137
.LBB3_240:
	mov.n	a14, a15
	float.s	f10, a14, 0
	ule.s	b0, f9, f10
	mov.n	a15, a8
	bf	b0, .LBB3_267
	j	.LBB3_138
.LBB3_267:
	j	.LBB3_139
.LBB3_241:
	mov.n	a3, a6
	mov.n	a15, a13
	un.s	b0, f9, f9
	mov.n	a6, a9
	bf	b0, .LBB3_242
	j	.LBB3_143
.LBB3_242:
	mov.n	a6, a3
	float.s	f10, a6, 0
	ule.s	b0, f9, f10
	mov.n	a13, a8
	bf	b0, .LBB3_268
	j	.LBB3_144
.LBB3_268:
	j	.LBB3_145
.LBB3_243:
	trunc.s	a10, f8, 0
	lsi	f9, a1, 236
	ule.s	b0, f8, f9
	bt	b0, .LBB3_244
	j	.LBB3_147
.LBB3_244:
	mov.n	a12, a10
	un.s	b0, f8, f8
	mov.n	a10, a9
	bf	b0, .LBB3_245
	j	.LBB3_148
.LBB3_245:
	mov.n	a10, a12
	float.s	f9, a10, 0
	olt.s	b0, f8, f9
	bt	b0, .LBB3_269
	j	.LBB3_149
.LBB3_269:
	j	.LBB3_150
.LBB3_246:
	movi.n	a2, 0
	retw.n
.LBB3_247:
	movi.n	a8, 16
	j	.LBB3_249
.LBB3_248:
	movi.n	a8, 72
.LBB3_249:
	movi	a9, 648
	add.n	a9, a1, a9
	addi	a9, a9, 0
	add.n	a8, a9, a8
	l32i.n	a7, a8, 48
	l32r	a8, .LCPI3_99
	mov.n	a10, a7
	callx8	a8
	l8ui	a8, a7, 120
	movi.n	a2, 0
	retw.n
.LBB3_250:
	movi.n	a8, 1
	l32i	a9, a1, 128
	and	a10, a9, a8
	l32r	a8, .LCPI3_98
	callx8	a8
	movi.n	a2, 0
	retw.n
.LBB3_251:
	mov.n	a8, a12
.LBB3_252:
	movi	a11, 932
	l32r	a12, .LCPI3_85
	l32r	a9, .LCPI3_87
	mov.n	a10, a8
	callx8	a9
.LBB3_253:
	mov.n	a10, a12
.LBB3_254:
	movi	a11, 932
	l32r	a12, .LCPI3_85
	l32r	a8, .LCPI3_86
	callx8	a8
.LBB3_255:
	mov.n	a10, a12
.LBB3_256:
	movi	a11, 932
	l32r	a12, .LCPI3_85
	l32r	a8, .LCPI3_88
	callx8	a8
.LBB3_257:
	mov.n	a8, a12
.LBB3_258:
	movi	a11, 932
	l32r	a12, .LCPI3_85
	l32r	a9, .LCPI3_89
	mov.n	a10, a8
	callx8	a9
.LBB3_259:
	l32r	a12, .LCPI3_92
	l32r	a8, .LCPI3_93
	l32i	a11, a1, 192
	callx8	a8
.Lfunc_end3:
	.size	wanted_resources_draw, .Lfunc_end3-wanted_resources_draw

	.type	.Lanon.fdf108cebf9bbcd88041d600770dd916.0,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.fdf108cebf9bbcd88041d600770dd916.0:
	.asciz	"/Users/xyz/Documents/Codex/2026-11-26/i-want-to-make-a-simulator/outputs/wanted-round/src/countup_assets.rs"
	.size	.Lanon.fdf108cebf9bbcd88041d600770dd916.0, 108

	.type	.Lanon.fdf108cebf9bbcd88041d600770dd916.1,@object
	.section	.rodata..Lanon.fdf108cebf9bbcd88041d600770dd916.1,"a",@progbits
	.p2align	2, 0x0
.Lanon.fdf108cebf9bbcd88041d600770dd916.1:
	.word	.Lanon.fdf108cebf9bbcd88041d600770dd916.0
	.asciz	"k\000\000\000~\001\000\000%\000\000"
	.size	.Lanon.fdf108cebf9bbcd88041d600770dd916.1, 16

	.type	.Lanon.fdf108cebf9bbcd88041d600770dd916.2,@object
	.section	.rodata..Lanon.fdf108cebf9bbcd88041d600770dd916.2,"a",@progbits
	.p2align	2, 0x0
.Lanon.fdf108cebf9bbcd88041d600770dd916.2:
	.word	.Lanon.fdf108cebf9bbcd88041d600770dd916.0
	.asciz	"k\000\000\000\237\001\000\000\t\000\000"
	.size	.Lanon.fdf108cebf9bbcd88041d600770dd916.2, 16

	.type	.Lanon.fdf108cebf9bbcd88041d600770dd916.3,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.fdf108cebf9bbcd88041d600770dd916.3:
	.asciz	"/Users/xyz/Documents/Codex/2026-11-26/i-want-to-make-a-simulator/outputs/wanted-round/src/text_presentation/resources.rs"
	.size	.Lanon.fdf108cebf9bbcd88041d600770dd916.3, 121

	.type	.Lanon.fdf108cebf9bbcd88041d600770dd916.4,@object
	.section	.rodata..Lanon.fdf108cebf9bbcd88041d600770dd916.4,"a",@progbits
	.p2align	3, 0x0
.Lanon.fdf108cebf9bbcd88041d600770dd916.4:
	.asciz	"\000\000\000\000\000\000\360?\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000"
	.size	.Lanon.fdf108cebf9bbcd88041d600770dd916.4, 24

	.type	.Lanon.fdf108cebf9bbcd88041d600770dd916.5,@object
	.section	.rodata..Lanon.fdf108cebf9bbcd88041d600770dd916.5,"a",@progbits
	.p2align	2, 0x0
.Lanon.fdf108cebf9bbcd88041d600770dd916.5:
	.word	.Lanon.fdf108cebf9bbcd88041d600770dd916.3
	.asciz	"x\000\000\000*\001\000\000/\000\000"
	.size	.Lanon.fdf108cebf9bbcd88041d600770dd916.5, 16

	.type	.Lanon.fdf108cebf9bbcd88041d600770dd916.6,@object
	.section	.rodata..Lanon.fdf108cebf9bbcd88041d600770dd916.6,"a",@progbits
.Lanon.fdf108cebf9bbcd88041d600770dd916.6:
	.byte	120
	.size	.Lanon.fdf108cebf9bbcd88041d600770dd916.6, 1

	.type	.Lanon.fdf108cebf9bbcd88041d600770dd916.7,@object
	.section	.rodata..Lanon.fdf108cebf9bbcd88041d600770dd916.7,"a",@progbits
.Lanon.fdf108cebf9bbcd88041d600770dd916.7:
	.byte	46
	.size	.Lanon.fdf108cebf9bbcd88041d600770dd916.7, 1

	.type	.Lanon.fdf108cebf9bbcd88041d600770dd916.8,@object
	.section	.rodata..Lanon.fdf108cebf9bbcd88041d600770dd916.8,"a",@progbits
	.p2align	2, 0x0
.Lanon.fdf108cebf9bbcd88041d600770dd916.8:
	.word	.Lanon.fdf108cebf9bbcd88041d600770dd916.0
	.asciz	"k\000\000\000\331\000\000\000\024\000\000"
	.size	.Lanon.fdf108cebf9bbcd88041d600770dd916.8, 16

	.type	.Lanon.fdf108cebf9bbcd88041d600770dd916.9,@object
	.section	.rodata..Lanon.fdf108cebf9bbcd88041d600770dd916.9,"a",@progbits
.Lanon.fdf108cebf9bbcd88041d600770dd916.9:
	.byte	44
	.size	.Lanon.fdf108cebf9bbcd88041d600770dd916.9, 1

	.ident	"rustc version 1.97.0-nightly (8ea53bcd7 2026-07-08) (1.97.0.0)"
	.section	".note.GNU-stack","",@progbits
