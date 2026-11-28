	.file	"wanted_text_xtensa_check.2a49fa0d379f07e7-cgu.0"
	.literal_position
	.literal .LCPI0_0, _RNvXsi_NtNtNtCsl0oeNk2RCTH_4core3fmt3num3impyNtB9_7Display3fmt
	.literal .LCPI0_1, .Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.9
	.literal .LCPI0_2, .Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.0
	.literal .LCPI0_3, _RNvNtCsl0oeNk2RCTH_4core3fmt5write
	.text
	.section	.text._RINvMNtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB3_3KeyKjc0_E6numberyECs3D6oIsrT79z_24wanted_text_xtensa_check,"ax",@progbits
	.p2align	2
	.type	_RINvMNtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB3_3KeyKjc0_E6numberyECs3D6oIsrT79z_24wanted_text_xtensa_check,@function
_RINvMNtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB3_3KeyKjc0_E6numberyECs3D6oIsrT79z_24wanted_text_xtensa_check:
	entry	a1, 48
	mov.n	a10, a2
	s32i.n	a5, a1, 4
	s32i.n	a4, a1, 0
	l32r	a8, .LCPI0_0
	s32i.n	a8, a1, 12
	addi	a8, a1, 0
	s32i.n	a8, a1, 8
	l32r	a11, .LCPI0_1
	l32r	a12, .LCPI0_2
	addi	a13, a1, 8
	l32r	a8, .LCPI0_3
	callx8	a8
	addi.n	a2, a10, -1
	retw.n
.Lfunc_end0:
	.size	_RINvMNtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB3_3KeyKjc0_E6numberyECs3D6oIsrT79z_24wanted_text_xtensa_check, .Lfunc_end0-_RINvMNtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB3_3KeyKjc0_E6numberyECs3D6oIsrT79z_24wanted_text_xtensa_check

	.literal_position
	.literal .LCPI1_0, _RNvXs3_NtNtNtCsl0oeNk2RCTH_4core3fmt3num3imptNtB9_7Display3fmt
	.literal .LCPI1_1, .Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.9
	.literal .LCPI1_2, .Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.0
	.literal .LCPI1_3, _RNvNtCsl0oeNk2RCTH_4core3fmt5write
	.literal .LCPI1_4, _RNvNtCsl0oeNk2RCTH_4core3fmt5write
	.section	.text._RINvMNtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB3_3KeyKjc0_E6numberyECs3D6oIsrT79z_24wanted_text_xtensa_check,"ax",@progbits
	.section	.text._RNvMNtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB2_3KeyKjc0_E6arraysCs3D6oIsrT79z_24wanted_text_xtensa_check,"ax",@progbits
	.p2align	2
	.type	_RNvMNtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB2_3KeyKjc0_E6arraysCs3D6oIsrT79z_24wanted_text_xtensa_check,@function
_RNvMNtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB2_3KeyKjc0_E6arraysCs3D6oIsrT79z_24wanted_text_xtensa_check:
	entry	a1, 64
	mov.n	a7, a2
	beqz	a3, .LBB1_4
	movi	a2, 255
	beqz	a4, .LBB1_12
	addx2	a8, a4, a3
	addi	a8, a8, -2
	l16ui	a8, a8, 0
	s16i	a8, a1, 22
	l32r	a6, .LCPI1_0
	s32i.n	a6, a1, 28
	addi	a8, a1, 22
	s32i.n	a8, a1, 24
	l32r	a11, .LCPI1_1
	l32r	a12, .LCPI1_2
	addi	a13, a1, 24
	l32r	a8, .LCPI1_3
	mov.n	a10, a7
	callx8	a8
	movi.n	a13, 0
	beqz	a10, .LBB1_6
	mov.n	a2, a13
	retw.n
.LBB1_4:
	l32i	a8, a7, 192
	movi	a9, 191
	bgeu	a9, a8, .LBB1_11
	movi.n	a2, 0
	retw.n
.LBB1_6:
	_slli	a4, a4, 1
	addi	a3, a3, -4
	movi	a9, 191
	movi.n	a14, 95
	l32r	a11, .LCPI1_1
	l32r	a12, .LCPI1_2
	l32r	a5, .LCPI1_4
.LBB1_7:
	beqi	a4, 2, .LBB1_12
	l32i	a8, a7, 192
	bltu	a9, a8, .LBB1_10
	s32i.n	a9, a1, 16
	add.n	a9, a7, a8
	s8i	a14, a9, 0
	addi.n	a8, a8, 1
	s32i	a8, a7, 192
	add.n	a8, a3, a4
	l16ui	a8, a8, 0
	s16i	a8, a1, 22
	s32i.n	a6, a1, 28
	addi	a8, a1, 22
	s32i.n	a8, a1, 24
	s32i.n	a13, a1, 12
	addi	a13, a1, 24
	mov.n	a10, a7
	s32i.n	a3, a1, 8
	s32i.n	a14, a1, 4
	s32i.n	a6, a1, 0
	mov.n	a6, a11
	mov.n	a3, a12
	callx8	a5
	mov.n	a12, a3
	mov.n	a11, a6
	l32i.n	a6, a1, 0
	l32i.n	a13, a1, 12
	l32i.n	a14, a1, 4
	l32i.n	a9, a1, 16
	l32i.n	a3, a1, 8
	addi	a4, a4, -2
	beqz	a10, .LBB1_7
.LBB1_10:
	mov.n	a2, a13
	retw.n
.LBB1_11:
	add.n	a9, a7, a8
	movi.n	a10, 48
	s8i	a10, a9, 0
	addi.n	a8, a8, 1
	s32i	a8, a7, 192
	movi	a2, 255
.LBB1_12:
	retw.n
.Lfunc_end1:
	.size	_RNvMNtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB2_3KeyKjc0_E6arraysCs3D6oIsrT79z_24wanted_text_xtensa_check, .Lfunc_end1-_RNvMNtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB2_3KeyKjc0_E6arraysCs3D6oIsrT79z_24wanted_text_xtensa_check

	.literal_position
	.literal .LCPI2_0, 13824
	.section	.text._RNvMNtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB2_3KeyKjc0_E6arraysCs3D6oIsrT79z_24wanted_text_xtensa_check,"ax",@progbits
	.section	.text._RNvMs1_NtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCs3D6oIsrT79z_24wanted_text_xtensa_check,"ax",@progbits
	.p2align	2
	.type	_RNvMs1_NtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCs3D6oIsrT79z_24wanted_text_xtensa_check,@function
_RNvMs1_NtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCs3D6oIsrT79z_24wanted_text_xtensa_check:
	entry	a1, 32
	mov.n	a8, a2
	movi.n	a11, 0
	movi.n	a10, 1
	movi	a12, 216
	movi.n	a2, 2
	j	.LBB2_2
.LBB2_1:
	add.n	a11, a11, a12
	l32r	a9, .LCPI2_0
	beq	a11, a9, .LBB2_9
.LBB2_2:
	add.n	a9, a8, a11
	l32i.n	a13, a9, 0
	and	a13, a13, a10
	beqz	a13, .LBB2_1
	l32i.n	a13, a9, 12
	l32i.n	a14, a9, 8
	xor	a14, a14, a4
	xor	a13, a13, a5
	or	a13, a14, a13
	bnez	a13, .LBB2_1
	l32i.n	a8, a9, 0
	and	a8, a8, a10
	beqz	a8, .LBB2_9
	l32i	a8, a9, 212
	bnei	a8, 1, .LBB2_7
	movi.n	a8, 0
	s32i.n	a8, a9, 4
	s32i.n	a8, a9, 0
	j	.LBB2_8
.LBB2_7:
	addi.n	a8, a8, -1
	s32i	a8, a9, 212
.LBB2_8:
	movi	a2, 255
.LBB2_9:
	retw.n
.Lfunc_end2:
	.size	_RNvMs1_NtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCs3D6oIsrT79z_24wanted_text_xtensa_check, .Lfunc_end2-_RNvMs1_NtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCs3D6oIsrT79z_24wanted_text_xtensa_check

	.literal_position
	.literal .LCPI3_0, memcpy
	.section	.text._RNvMs1_NtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCs3D6oIsrT79z_24wanted_text_xtensa_check,"ax",@progbits
	.section	.text._RNvXs_NtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB4_3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write9write_strCs3D6oIsrT79z_24wanted_text_xtensa_check,"ax",@progbits
	.p2align	2
	.type	_RNvXs_NtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB4_3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write9write_strCs3D6oIsrT79z_24wanted_text_xtensa_check,@function
_RNvXs_NtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB4_3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write9write_strCs3D6oIsrT79z_24wanted_text_xtensa_check:
	entry	a1, 32
	l32i	a8, a2, 192
	add.n	a7, a8, a4
	movi.n	a10, 0
	movi.n	a9, 1
	movi	a12, 192
	mov.n	a11, a9
	bgeu	a12, a7, .LBB3_4
	bgeu	a7, a8, .LBB3_5
.LBB3_2:
	or	a6, a9, a11
	beqz	a6, .LBB3_6
.LBB3_3:
	movi.n	a8, 1
	and	a2, a6, a8
	retw.n
.LBB3_4:
	mov.n	a11, a10
	bltu	a7, a8, .LBB3_2
.LBB3_5:
	mov.n	a9, a10
	or	a6, a9, a11
	bnez	a6, .LBB3_3
.LBB3_6:
	add.n	a10, a2, a8
	l32r	a8, .LCPI3_0
	mov.n	a11, a3
	mov.n	a12, a4
	callx8	a8
	s32i	a7, a2, 192
	movi.n	a8, 1
	and	a2, a6, a8
	retw.n
.Lfunc_end3:
	.size	_RNvXs_NtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB4_3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write9write_strCs3D6oIsrT79z_24wanted_text_xtensa_check, .Lfunc_end3-_RNvXs_NtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB4_3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write9write_strCs3D6oIsrT79z_24wanted_text_xtensa_check

	.literal_position
	.literal .LCPI4_0, 2048
	.literal .LCPI4_1, 65535
	.literal .LCPI4_2, memcpy
	.section	.text._RNvXs_NtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB4_3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write9write_strCs3D6oIsrT79z_24wanted_text_xtensa_check,"ax",@progbits
	.section	.text._RNvYINtNtCs9Mx6SmzW0h0_12wanted_round7win_key3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write10write_charCs3D6oIsrT79z_24wanted_text_xtensa_check,"ax",@progbits
	.p2align	2
	.type	_RNvYINtNtCs9Mx6SmzW0h0_12wanted_round7win_key3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write10write_charCs3D6oIsrT79z_24wanted_text_xtensa_check,@function
_RNvYINtNtCs9Mx6SmzW0h0_12wanted_round7win_key3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write10write_charCs3D6oIsrT79z_24wanted_text_xtensa_check:
	entry	a1, 48
	movi.n	a8, 0
	s32i.n	a8, a1, 0
	movi	a9, 192
	bgeui	a3, 128, .LBB4_2
	s8i	a3, a1, 0
	movi.n	a12, 1
	j	.LBB4_7
.LBB4_2:
	movi.n	a11, 63
	and	a10, a3, a11
	movi	a12, -128
	or	a10, a10, a12
	srli	a14, a3, 6
	l32r	a13, .LCPI4_0
	bgeu	a3, a13, .LBB4_4
	s8i	a10, a1, 1
	or	a10, a14, a9
	s8i	a10, a1, 0
	movi.n	a12, 2
	j	.LBB4_7
.LBB4_4:
	srli	a13, a3, 12
	and	a14, a14, a11
	or	a14, a14, a12
	l32r	a15, .LCPI4_1
	bltu	a15, a3, .LBB4_6
	s8i	a10, a1, 2
	s8i	a14, a1, 1
	movi	a10, 224
	or	a10, a13, a10
	s8i	a10, a1, 0
	movi.n	a12, 3
	j	.LBB4_7
.LBB4_6:
	extui	a15, a3, 18, 14
	movi.n	a7, -16
	or	a15, a15, a7
	and	a11, a13, a11
	or	a11, a11, a12
	s8i	a10, a1, 3
	s8i	a14, a1, 2
	s8i	a11, a1, 1
	s8i	a15, a1, 0
	movi.n	a12, 4
.LBB4_7:
	movi.n	a11, 1
	l32i	a10, a2, 192
	add.n	a7, a10, a12
	mov.n	a13, a11
	bgeu	a9, a7, .LBB4_11
	bgeu	a7, a10, .LBB4_12
.LBB4_9:
	or	a6, a11, a13
	beqz	a6, .LBB4_13
.LBB4_10:
	movi.n	a8, 1
	and	a2, a6, a8
	retw.n
.LBB4_11:
	mov.n	a13, a8
	bltu	a7, a10, .LBB4_9
.LBB4_12:
	mov.n	a11, a8
	or	a6, a11, a13
	bnez	a6, .LBB4_10
.LBB4_13:
	add.n	a10, a2, a10
	addi	a11, a1, 0
	l32r	a8, .LCPI4_2
	callx8	a8
	s32i	a7, a2, 192
	movi.n	a8, 1
	and	a2, a6, a8
	retw.n
.Lfunc_end4:
	.size	_RNvYINtNtCs9Mx6SmzW0h0_12wanted_round7win_key3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write10write_charCs3D6oIsrT79z_24wanted_text_xtensa_check, .Lfunc_end4-_RNvYINtNtCs9Mx6SmzW0h0_12wanted_round7win_key3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write10write_charCs3D6oIsrT79z_24wanted_text_xtensa_check

	.literal_position
	.literal .LCPI5_0, memcpy
	.literal .LCPI5_1, .Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.9
	.literal .LCPI5_2, _RNvNtCsl0oeNk2RCTH_4core3fmt5write
	.section	.text._RNvYINtNtCs9Mx6SmzW0h0_12wanted_round7win_key3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write10write_charCs3D6oIsrT79z_24wanted_text_xtensa_check,"ax",@progbits
	.section	.text._RNvYINtNtCs9Mx6SmzW0h0_12wanted_round7win_key3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write9write_fmtCs3D6oIsrT79z_24wanted_text_xtensa_check,"ax",@progbits
	.p2align	2
	.type	_RNvYINtNtCs9Mx6SmzW0h0_12wanted_round7win_key3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write9write_fmtCs3D6oIsrT79z_24wanted_text_xtensa_check,@function
_RNvYINtNtCs9Mx6SmzW0h0_12wanted_round7win_key3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write9write_fmtCs3D6oIsrT79z_24wanted_text_xtensa_check:
	entry	a1, 32
	movi.n	a10, 1
	and	a8, a4, a10
	bnez	a8, .LBB5_3
	l32r	a11, .LCPI5_1
	l32r	a8, .LCPI5_2
	mov.n	a10, a2
	mov.n	a12, a3
	mov.n	a13, a4
	callx8	a8
.LBB5_2:
	mov.n	a2, a10
	retw.n
.LBB5_3:
	srli	a12, a4, 1
	l32i	a8, a2, 192
	add.n	a7, a8, a12
	mov.n	a9, a10
	bltu	a7, a8, .LBB5_5
	movi.n	a9, 0
.LBB5_5:
	bnez	a9, .LBB5_2
	movi	a9, 192
	bltu	a9, a7, .LBB5_2
	add.n	a10, a2, a8
	l32r	a8, .LCPI5_0
	mov.n	a11, a3
	callx8	a8
	s32i	a7, a2, 192
	movi.n	a10, 0
	mov.n	a2, a10
	retw.n
.Lfunc_end5:
	.size	_RNvYINtNtCs9Mx6SmzW0h0_12wanted_round7win_key3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write9write_fmtCs3D6oIsrT79z_24wanted_text_xtensa_check, .Lfunc_end5-_RNvYINtNtCs9Mx6SmzW0h0_12wanted_round7win_key3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write9write_fmtCs3D6oIsrT79z_24wanted_text_xtensa_check

	.literal_position
	.literal .LCPI6_0, 298256
	.section	.text._RNvYINtNtCs9Mx6SmzW0h0_12wanted_round7win_key3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write9write_fmtCs3D6oIsrT79z_24wanted_text_xtensa_check,"ax",@progbits
	.section	.text.wanted_keyed_layer_bytes,"ax",@progbits
	.global	wanted_keyed_layer_bytes
	.p2align	2
	.type	wanted_keyed_layer_bytes,@function
wanted_keyed_layer_bytes:
	entry	a1, 32
	l32r	a2, .LCPI6_0
	retw.n
.Lfunc_end6:
	.size	wanted_keyed_layer_bytes, .Lfunc_end6-wanted_keyed_layer_bytes

	.literal_position
	.literal .LCPI7_0, 14600
	.literal .LCPI7_1, 298236
	.literal .LCPI7_2, 263404
	.literal .LCPI7_3, memcmp
	.literal .LCPI7_4, 13824
	.literal .LCPI7_5, -247552
	.literal .LCPI7_6, 262152
	.literal .LCPI7_7, 269880
	.literal .LCPI7_8, 269882
	.literal .LCPI7_9, 269872
	.literal .LCPI7_10, 269868
	.literal .LCPI7_11, 269864
	.literal .LCPI7_12, 7736
	.literal .LCPI7_13, 7716
	.literal .LCPI7_14, 7712
	.literal .LCPI7_15, 7728
	.literal .LCPI7_16, _RNvMNtCs9Mx6SmzW0h0_12wanted_round17text_presentationNtB2_5Actor11request_end
	.section	.text.wanted_keyed_layer_bytes,"ax",@progbits
	.section	.text.wanted_keyed_layer_end,"ax",@progbits
	.global	wanted_keyed_layer_end
	.p2align	2
	.type	wanted_keyed_layer_end,@function
wanted_keyed_layer_end:
	entry	a1, 48
	s32i.n	a3, a1, 12
	l32r	a8, .LCPI7_1
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	movi.n	a7, 0
	bnez	a8, .LBB7_20
	l32r	a8, .LCPI7_2
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	bnez	a8, .LBB7_20
	l32r	a8, .LCPI7_0
	add.n	a8, a2, a8
	s32i.n	a8, a1, 0
	l32i.n	a8, a1, 12
	l32i	a8, a8, 192
	s32i.n	a8, a1, 4
	movi.n	a5, 0
	movi	a4, 216
	movi.n	a15, 1
	movi	a7, 192
	l32r	a6, .LCPI7_3
	s32i.n	a15, a1, 8
	j	.LBB7_4
.LBB7_3:
	add.n	a5, a5, a4
	l32r	a8, .LCPI7_4
	bne	a5, a8, .LBB7_4
	j	.LBB7_19
.LBB7_4:
	add.n	a3, a2, a5
	l32i.n	a8, a3, 0
	and	a8, a8, a15
	beqz	a8, .LBB7_3
	addi	a10, a3, 16
	l32i.n	a11, a1, 12
	mov.n	a12, a7
	callx8	a6
	l32i.n	a15, a1, 8
	bnez	a10, .LBB7_3
	l32i	a8, a3, 208
	l32i.n	a9, a1, 4
	bne	a8, a9, .LBB7_3
	l32i.n	a9, a3, 12
	l32i.n	a10, a3, 8
	l32r	a11, .LCPI7_5
	l32r	a12, .LCPI7_6
	j	.LBB7_9
.LBB7_8:
	l32r	a8, .LCPI7_12
	add.n	a11, a11, a8
	beqz	a11, .LBB7_19
.LBB7_9:
	add.n	a8, a2, a11
	add.n	a13, a8, a12
	l32i.n	a14, a13, 4
	l32i.n	a13, a13, 0
	and	a13, a13, a14
	beqi	a13, -1, .LBB7_8
	l32r	a13, .LCPI7_7
	add.n	a13, a8, a13
	l8ui	a13, a13, 0
	bnei	a13, 1, .LBB7_8
	l32r	a13, .LCPI7_8
	add.n	a13, a8, a13
	l8ui	a13, a13, 0
	bnez	a13, .LBB7_8
	l32r	a13, .LCPI7_9
	add.n	a13, a8, a13
	l32i.n	a14, a13, 4
	xor	a14, a14, a9
	l32i.n	a13, a13, 0
	xor	a13, a13, a10
	or	a13, a13, a14
	bnez	a13, .LBB7_8
	l32r	a9, .LCPI7_10
	add.n	a9, a8, a9
	l8ui	a10, a9, 0
	movi.n	a7, 0
	movi.n	a9, 31
	bltu	a9, a10, .LBB7_20
	l32r	a9, .LCPI7_12
	mull	a9, a10, a9
	l32i.n	a11, a1, 0
	add.n	a9, a11, a9
	l32i.n	a11, a9, 4
	l32i.n	a12, a9, 0
	and	a11, a12, a11
	beqi	a11, -1, .LBB7_20
	l32r	a11, .LCPI7_13
	add.n	a11, a9, a11
	l8ui	a11, a11, 0
	bne	a11, a10, .LBB7_20
	l32r	a10, .LCPI7_11
	add.n	a8, a8, a10
	l32i.n	a8, a8, 0
	l32r	a10, .LCPI7_14
	add.n	a10, a9, a10
	l32i.n	a10, a10, 0
	bne	a10, a8, .LBB7_20
	l32r	a8, .LCPI7_15
	add.n	a8, a9, a8
	movi	a10, 256
	s16i	a10, a8, 0
	l32i	a8, a9, 100
	l32i	a10, a9, 96
	and	a8, a10, a8
	beqi	a8, -1, .LBB7_19
	addi	a10, a9, 96
	l32r	a8, .LCPI7_16
	callx8	a8
	l32i.n	a15, a1, 8
	movi	a8, 255
	and	a9, a10, a8
	bne	a9, a8, .LBB7_20
.LBB7_19:
	mov.n	a7, a15
.LBB7_20:
	mov.n	a2, a7
	retw.n
.Lfunc_end7:
	.size	wanted_keyed_layer_end, .Lfunc_end7-wanted_keyed_layer_end

	.literal_position
	.literal .LCPI8_0, 263256
	.literal .LCPI8_1, memset
	.literal .LCPI8_2, 254416
	.literal .LCPI8_3, 246680
	.literal .LCPI8_4, 238944
	.literal .LCPI8_5, 231208
	.literal .LCPI8_6, 223472
	.literal .LCPI8_7, 215736
	.literal .LCPI8_8, 208000
	.literal .LCPI8_9, 200264
	.literal .LCPI8_10, 192528
	.literal .LCPI8_11, 184792
	.literal .LCPI8_12, 177056
	.literal .LCPI8_13, 169320
	.literal .LCPI8_14, 161584
	.literal .LCPI8_15, 153848
	.literal .LCPI8_16, 146112
	.literal .LCPI8_17, 138376
	.literal .LCPI8_18, 130640
	.literal .LCPI8_19, 122904
	.literal .LCPI8_20, 115168
	.literal .LCPI8_21, 107432
	.literal .LCPI8_22, 99696
	.literal .LCPI8_23, 91960
	.literal .LCPI8_24, 84224
	.literal .LCPI8_25, 76488
	.literal .LCPI8_26, 68752
	.literal .LCPI8_27, 61020
	.literal .LCPI8_28, 61016
	.literal .LCPI8_29, 53284
	.literal .LCPI8_30, 53280
	.literal .LCPI8_31, 45548
	.literal .LCPI8_32, 45544
	.literal .LCPI8_33, 37812
	.literal .LCPI8_34, 37808
	.literal .LCPI8_35, 30076
	.literal .LCPI8_36, 30072
	.literal .LCPI8_37, 22340
	.literal .LCPI8_38, 22336
	.literal .LCPI8_39, 14604
	.literal .LCPI8_40, 14600
	.literal .LCPI8_41, 262184
	.literal .LCPI8_42, .Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.6
	.literal .LCPI8_43, 263208
	.literal .LCPI8_44, 263212
	.literal .LCPI8_45, memset
	.literal .LCPI8_46, 297136
	.literal .LCPI8_47, 296048
	.literal .LCPI8_48, 294960
	.literal .LCPI8_49, 293872
	.literal .LCPI8_50, 292784
	.literal .LCPI8_51, 291696
	.literal .LCPI8_52, 290608
	.literal .LCPI8_53, 289520
	.literal .LCPI8_54, 288432
	.literal .LCPI8_55, 287344
	.literal .LCPI8_56, 286256
	.literal .LCPI8_57, 285168
	.literal .LCPI8_58, 284080
	.literal .LCPI8_59, 282992
	.literal .LCPI8_60, 281904
	.literal .LCPI8_61, 280816
	.literal .LCPI8_62, 279728
	.literal .LCPI8_63, 278640
	.literal .LCPI8_64, 277552
	.literal .LCPI8_65, 276464
	.literal .LCPI8_66, 275376
	.literal .LCPI8_67, 274288
	.literal .LCPI8_68, 273200
	.literal .LCPI8_69, 272112
	.literal .LCPI8_70, 271024
	.literal .LCPI8_71, 269936
	.literal .LCPI8_72, 268848
	.literal .LCPI8_73, 267760
	.literal .LCPI8_74, 266672
	.literal .LCPI8_75, 265584
	.literal .LCPI8_76, 264496
	.literal .LCPI8_77, 263408
	.literal .LCPI8_78, 263384
	.literal .LCPI8_79, 263392
	.literal .LCPI8_80, 262168
	.literal .LCPI8_81, 298236
	.literal .LCPI8_82, 298224
	.literal .LCPI8_83, 263404
	.literal .LCPI8_84, 14580
	.literal .LCPI8_85, 14576
	.literal .LCPI8_86, 14556
	.literal .LCPI8_87, 14552
	.literal .LCPI8_88, 14532
	.literal .LCPI8_89, 14528
	.literal .LCPI8_90, 14508
	.literal .LCPI8_91, 14504
	.literal .LCPI8_92, 14484
	.literal .LCPI8_93, 14480
	.literal .LCPI8_94, 14460
	.literal .LCPI8_95, 14456
	.literal .LCPI8_96, 14436
	.literal .LCPI8_97, 14432
	.literal .LCPI8_98, 14412
	.literal .LCPI8_99, 14408
	.literal .LCPI8_100, 14388
	.literal .LCPI8_101, 14384
	.literal .LCPI8_102, 14364
	.literal .LCPI8_103, 14360
	.literal .LCPI8_104, 14340
	.literal .LCPI8_105, 14316
	.literal .LCPI8_106, 14312
	.literal .LCPI8_107, 14292
	.literal .LCPI8_108, 14288
	.literal .LCPI8_109, 14268
	.literal .LCPI8_110, 14264
	.literal .LCPI8_111, 14244
	.literal .LCPI8_112, 14240
	.literal .LCPI8_113, 14220
	.literal .LCPI8_114, 14216
	.literal .LCPI8_115, 14196
	.literal .LCPI8_116, 14192
	.literal .LCPI8_117, 14172
	.literal .LCPI8_118, 14168
	.literal .LCPI8_119, 14148
	.literal .LCPI8_120, 14144
	.literal .LCPI8_121, 14124
	.literal .LCPI8_122, 14120
	.literal .LCPI8_123, 14100
	.literal .LCPI8_124, 14096
	.literal .LCPI8_125, 14076
	.literal .LCPI8_126, 14072
	.literal .LCPI8_127, 14052
	.literal .LCPI8_128, 14048
	.literal .LCPI8_129, 14028
	.literal .LCPI8_130, 14024
	.literal .LCPI8_131, 14004
	.literal .LCPI8_132, 14000
	.literal .LCPI8_133, 13980
	.literal .LCPI8_134, 13976
	.literal .LCPI8_135, 13956
	.literal .LCPI8_136, 13952
	.literal .LCPI8_137, 13932
	.literal .LCPI8_138, 13928
	.literal .LCPI8_139, 13908
	.literal .LCPI8_140, 13904
	.literal .LCPI8_141, 13884
	.literal .LCPI8_142, 13880
	.literal .LCPI8_143, 13860
	.literal .LCPI8_144, 13856
	.literal .LCPI8_145, 13836
	.literal .LCPI8_146, 13832
	.literal .LCPI8_147, 13828
	.literal .LCPI8_148, 13612
	.literal .LCPI8_149, 13608
	.literal .LCPI8_150, 13396
	.literal .LCPI8_151, 13392
	.literal .LCPI8_152, 13180
	.literal .LCPI8_153, 13176
	.literal .LCPI8_154, 12964
	.literal .LCPI8_155, 12960
	.literal .LCPI8_156, 12748
	.literal .LCPI8_157, 12744
	.literal .LCPI8_158, 12532
	.literal .LCPI8_159, 12528
	.literal .LCPI8_160, 12316
	.literal .LCPI8_161, 12312
	.literal .LCPI8_162, 12100
	.literal .LCPI8_163, 12096
	.literal .LCPI8_164, 11884
	.literal .LCPI8_165, 11880
	.literal .LCPI8_166, 11668
	.literal .LCPI8_167, 11664
	.literal .LCPI8_168, 11452
	.literal .LCPI8_169, 11448
	.literal .LCPI8_170, 11236
	.literal .LCPI8_171, 11232
	.literal .LCPI8_172, 11020
	.literal .LCPI8_173, 11016
	.literal .LCPI8_174, 10804
	.literal .LCPI8_175, 10800
	.literal .LCPI8_176, 10588
	.literal .LCPI8_177, 10584
	.literal .LCPI8_178, 10372
	.literal .LCPI8_179, 10368
	.literal .LCPI8_180, 10156
	.literal .LCPI8_181, 10152
	.literal .LCPI8_182, 9940
	.literal .LCPI8_183, 9936
	.literal .LCPI8_184, 9724
	.literal .LCPI8_185, 9720
	.literal .LCPI8_186, 9508
	.literal .LCPI8_187, 9504
	.literal .LCPI8_188, 9292
	.literal .LCPI8_189, 9288
	.literal .LCPI8_190, 9076
	.literal .LCPI8_191, 9072
	.literal .LCPI8_192, 8860
	.literal .LCPI8_193, 8856
	.literal .LCPI8_194, 8644
	.literal .LCPI8_195, 8640
	.literal .LCPI8_196, 8428
	.literal .LCPI8_197, 8424
	.literal .LCPI8_198, 8212
	.literal .LCPI8_199, 8208
	.literal .LCPI8_200, 7996
	.literal .LCPI8_201, 7992
	.literal .LCPI8_202, 7780
	.literal .LCPI8_203, 7776
	.literal .LCPI8_204, 7564
	.literal .LCPI8_205, 7560
	.literal .LCPI8_206, 7348
	.literal .LCPI8_207, 7344
	.literal .LCPI8_208, 7132
	.literal .LCPI8_209, 7128
	.literal .LCPI8_210, 6916
	.literal .LCPI8_211, 6700
	.literal .LCPI8_212, 6696
	.literal .LCPI8_213, 6484
	.literal .LCPI8_214, 6480
	.literal .LCPI8_215, 6268
	.literal .LCPI8_216, 6264
	.literal .LCPI8_217, 6052
	.literal .LCPI8_218, 6048
	.literal .LCPI8_219, 5836
	.literal .LCPI8_220, 5832
	.literal .LCPI8_221, 5620
	.literal .LCPI8_222, 5616
	.literal .LCPI8_223, 5404
	.literal .LCPI8_224, 5400
	.literal .LCPI8_225, 5188
	.literal .LCPI8_226, 5184
	.literal .LCPI8_227, 4972
	.literal .LCPI8_228, 4968
	.literal .LCPI8_229, 4756
	.literal .LCPI8_230, 4752
	.literal .LCPI8_231, 4540
	.literal .LCPI8_232, 4536
	.literal .LCPI8_233, 4324
	.literal .LCPI8_234, 4320
	.literal .LCPI8_235, 4108
	.literal .LCPI8_236, 4104
	.literal .LCPI8_237, 3892
	.literal .LCPI8_238, 3888
	.literal .LCPI8_239, 3676
	.literal .LCPI8_240, 3672
	.literal .LCPI8_241, 3460
	.literal .LCPI8_242, 3456
	.literal .LCPI8_243, 3244
	.literal .LCPI8_244, 3240
	.literal .LCPI8_245, 3028
	.literal .LCPI8_246, 3024
	.literal .LCPI8_247, 2812
	.literal .LCPI8_248, 2808
	.literal .LCPI8_249, 2596
	.literal .LCPI8_250, 2592
	.literal .LCPI8_251, 2380
	.literal .LCPI8_252, 2376
	.literal .LCPI8_253, 2164
	.literal .LCPI8_254, 2160
	.literal .LCPI8_255, 298240
	.section	.text.wanted_keyed_layer_end,"ax",@progbits
	.section	.text.wanted_keyed_layer_init,"ax",@progbits
	.global	wanted_keyed_layer_init
	.p2align	2
	.type	wanted_keyed_layer_init,@function
wanted_keyed_layer_init:
	entry	a1, 32
	l32r	a8, .LCPI8_0
	add.n	a10, a2, a8
	movi.n	a7, 0
	movi	a12, 128
	l32r	a8, .LCPI8_1
	mov.n	a11, a7
	callx8	a8
	l32r	a8, .LCPI8_2
	add.n	a8, a2, a8
	movi.n	a6, -1
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_3
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_4
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_5
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_6
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_7
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_8
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_9
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_10
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_11
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_12
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_13
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_14
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_15
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_16
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_17
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_18
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_19
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_20
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_21
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_22
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_23
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_24
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_25
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_26
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_27
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_28
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_29
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_30
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_31
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_32
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_33
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_34
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_35
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_36
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_37
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_38
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_39
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_40
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_41
	l32r	a12, .LCPI8_42
	l32i.n	a9, a12, 12
	l32i.n	a10, a12, 8
	l32i.n	a11, a12, 4
	l32i.n	a12, a12, 0
.LBB8_1:
	add.n	a13, a2, a8
	s32i.n	a9, a13, 12
	s32i.n	a10, a13, 8
	s32i.n	a11, a13, 4
	s32i.n	a12, a13, 0
	addi	a8, a8, 16
	l32r	a13, .LCPI8_43
	bne	a8, a13, .LBB8_1
	l32r	a8, .LCPI8_44
	add.n	a10, a2, a8
	movi	a11, 255
	movi.n	a12, 44
	l32r	a8, .LCPI8_45
	callx8	a8
	l32r	a8, .LCPI8_46
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_47
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_48
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_49
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_50
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_51
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_52
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_53
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_54
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_55
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_56
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_57
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_58
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_59
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_60
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_61
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_62
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_63
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_64
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_65
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_66
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_67
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_68
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_69
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_70
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_71
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_72
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_73
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_74
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_75
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_76
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_77
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_78
	add.n	a8, a2, a8
	s32i.n	a7, a8, 4
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_43
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_79
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_80
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI8_81
	add.n	a8, a2, a8
	s8i	a7, a8, 0
	l32r	a8, .LCPI8_82
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_83
	add.n	a8, a2, a8
	s8i	a7, a8, 0
	l32r	a8, .LCPI8_84
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_85
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_86
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_87
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_88
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_89
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_90
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_91
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_92
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_93
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_94
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_95
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_96
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_97
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_98
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_99
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_100
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_101
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_102
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_103
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_104
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	addmi	a8, a2, 14336
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_105
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_106
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_107
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_108
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_109
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_110
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_111
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_112
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_113
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_114
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_115
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_116
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_117
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_118
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_119
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_120
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_121
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_122
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_123
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_124
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_125
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_126
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_127
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_128
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_129
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_130
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_131
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_132
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_133
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_134
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_135
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_136
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_137
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_138
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_139
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_140
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_141
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_142
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_143
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_144
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_145
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_146
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI8_147
	add.n	a8, a2, a8
	s32i.n	a7, a8, 0
	addmi	a9, a2, 13824
	movi.n	a8, 1
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI8_148
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_149
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_150
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_151
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_152
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_153
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_154
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_155
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_156
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_157
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_158
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_159
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_160
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_161
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_162
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_163
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_164
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_165
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_166
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_167
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_168
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_169
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_170
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_171
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_172
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_173
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_174
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_175
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_176
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_177
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_178
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_179
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_180
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_181
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_182
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_183
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_184
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_185
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_186
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_187
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_188
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_189
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_190
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_191
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_192
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_193
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_194
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_195
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_196
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_197
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_198
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_199
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_200
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_201
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_202
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_203
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_204
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_205
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_206
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_207
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_208
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_209
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_210
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	addmi	a9, a2, 6912
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_211
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_212
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_213
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_214
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_215
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_216
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_217
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_218
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_219
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_220
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_221
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_222
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_223
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_224
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_225
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_226
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_227
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_228
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_229
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_230
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_231
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_232
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_233
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_234
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_235
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_236
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_237
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_238
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_239
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_240
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_241
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_242
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_243
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_244
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_245
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_246
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_247
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_248
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_249
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_250
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_251
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_252
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_253
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	l32r	a9, .LCPI8_254
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	movi	a9, 1948
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	movi	a9, 1944
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	movi	a9, 1732
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	movi	a9, 1728
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	movi	a9, 1516
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	movi	a9, 1512
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	movi	a9, 1300
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	movi	a9, 1296
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	movi	a9, 1084
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	movi	a9, 1080
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	s32i	a7, a2, 868
	s32i	a7, a2, 864
	s32i	a7, a2, 652
	s32i	a7, a2, 648
	s32i	a7, a2, 436
	s32i	a7, a2, 432
	s32i	a7, a2, 220
	s32i	a7, a2, 216
	s32i.n	a7, a2, 4
	s32i.n	a7, a2, 0
	l32r	a9, .LCPI8_255
	add.n	a9, a2, a9
	s32i.n	a7, a9, 0
	mov.n	a2, a8
	retw.n
.Lfunc_end8:
	.size	wanted_keyed_layer_init, .Lfunc_end8-wanted_keyed_layer_init

	.literal_position
	.literal .LCPI9_0, .Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.5
	.literal .LCPI9_1, .Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.10
	.literal .LCPI9_2, memcpy
	.literal .LCPI9_3, 14600
	.literal .LCPI9_4, 263404
	.literal .LCPI9_5, 298236
	.literal .LCPI9_6, 263392
	.literal .LCPI9_7, 263400
	.literal .LCPI9_8, 263396
	.literal .LCPI9_9, 7736
	.literal .LCPI9_10, 7716
	.literal .LCPI9_11, 7712
	.literal .LCPI9_12, _RNvMNtCs9Mx6SmzW0h0_12wanted_round17text_presentationNtB2_5Actor11next_update
	.literal .LCPI9_13, memcpy
	.literal .LCPI9_14, memcpy
	.literal .LCPI9_15, memcpy
	.literal .LCPI9_16, memcpy
	.literal .LCPI9_17, 7703
	.literal .LCPI9_18, memcpy
	.literal .LCPI9_19, memcpy
	.literal .LCPI9_20, memcpy
	.literal .LCPI9_21, memcpy
	.literal .LCPI9_22, 263408
	.literal .LCPI9_23, 264476
	.literal .LCPI9_24, 264472
	.literal .LCPI9_25, memcpy
	.literal .LCPI9_26, _RNvMNtNtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resources6matrixNtB2_6Affine5valid
	.literal .LCPI9_27, 3176
	.literal .LCPI9_28, 3168
	.literal .LCPI9_29, 3160
	.literal .LCPI9_30, 3152
	.literal .LCPI9_31, 3180
	.literal .LCPI9_32, 3172
	.literal .LCPI9_33, 3164
	.literal .LCPI9_34, 3156
	.literal .LCPI9_35, 4800
	.literal .LCPI9_36, 4804
	.literal .LCPI9_37, 4808
	.literal .LCPI9_38, 4812
	.literal .LCPI9_39, 4816
	.literal .LCPI9_40, 4820
	.literal .LCPI9_41, 4824
	.literal .LCPI9_42, 4828
	.literal .LCPI9_43, memcpy
	.literal .LCPI9_44, memcpy
	.literal .LCPI9_45, 7700
	.literal .LCPI9_46, 7701
	.literal .LCPI9_47, 5048
	.literal .LCPI9_48, 7692
	.literal .LCPI9_49, 7704
	.literal .LCPI9_50, memcpy
	.literal .LCPI9_51, memcpy
	.literal .LCPI9_52, .LJTI9_0
	.literal .LCPI9_53, 263416
	.literal .LCPI9_54, memcpy
	.literal .LCPI9_55, memcpy
	.literal .LCPI9_56, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources11fit_content
	.literal .LCPI9_57, memcpy
	.literal .LCPI9_58, memcpy
	.literal .LCPI9_59, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources6bounds
	.literal .LCPI9_60, memcpy
	.literal .LCPI9_61, 263417
	.literal .LCPI9_62, memcpy
	.literal .LCPI9_63, 263464
	.literal .LCPI9_64, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources13number_bounds
	.literal .LCPI9_65, memcpy
	.literal .LCPI9_66, _RNvMNtCs9Mx6SmzW0h0_12wanted_round17text_presentationNtB2_5Actor19resolve_measurement
	.literal .LCPI9_67, 264440
	.literal .LCPI9_68, .Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.2
	.literal .LCPI9_69, memcpy
	.literal .LCPI9_70, memcpy
	.literal .LCPI9_71, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources6bounds
	.literal .LCPI9_72, memcpy
	.literal .LCPI9_73, memcpy
	.literal .LCPI9_74, memcpy
	.literal .LCPI9_75, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources11fit_content
	.literal .LCPI9_76, memcpy
	.literal .LCPI9_77, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources13number_matrix
	.literal .LCPI9_78, memcpy
	.literal .LCPI9_79, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources13number_matrix
	.literal .LCPI9_80, 263792
	.literal .LCPI9_81, 263776
	.literal .LCPI9_82, 263760
	.literal .LCPI9_83, 263768
	.literal .LCPI9_84, 263784
	.literal .LCPI9_85, _RNvMNtNtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resources6matrixNtB2_6Affine4then
	.literal .LCPI9_86, 263872
	.literal .LCPI9_87, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation7numbersNtB4_10NumberText12world_bounds
	.literal .LCPI9_88, 263848
	.literal .LCPI9_89, 263832
	.literal .LCPI9_90, 263816
	.literal .LCPI9_91, 263824
	.literal .LCPI9_92, 263840
	.literal .LCPI9_93, _RNvMNtNtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resources6matrixNtB2_6Affine4then
	.literal .LCPI9_94, 264008
	.literal .LCPI9_95, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation7numbersNtB4_10NumberText12world_bounds
	.literal .LCPI9_96, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources5outer
	.literal .LCPI9_97, _RNvMNtNtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resources6matrixNtB2_6Affine14signed_x_scale
	.literal .LCPI9_98, 2147483647
	.literal .LCPI9_99, 2146435072
	.literal .LCPI9_100, __subdf3
	.literal .LCPI9_101, -1075838976
	.literal .LCPI9_102, __muldf3
	.literal .LCPI9_103, __divdf3
	.literal .LCPI9_104, __muldf3
	.literal .LCPI9_105, __subdf3
	.literal .LCPI9_106, 1071644672
	.literal .LCPI9_107, __muldf3
	.literal .LCPI9_108, __divdf3
	.literal .LCPI9_109, __muldf3
	.literal .LCPI9_110, 263552
	.literal .LCPI9_111, 263553
	.literal .LCPI9_112, 1202590843
	.literal .LCPI9_113, -1080788255
	.literal .LCPI9_114, __adddf3
	.literal .LCPI9_115, 1072693248
	.literal .LCPI9_116, 263544
	.literal .LCPI9_117, memcpy
	.literal .LCPI9_118, .Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.3
	.literal .LCPI9_119, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.literal .LCPI9_120, __adddf3
	.literal .LCPI9_121, __muldf3
	.literal .LCPI9_122, 264464
	.literal .LCPI9_123, _RNvNtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resources3set
	.literal .LCPI9_124, memset
	.literal .LCPI9_125, _RNvNtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resources3set
	.literal .LCPI9_126, 263480
	.literal .LCPI9_127, 263472
	.literal .LCPI9_128, 263488
	.literal .LCPI9_129, memcpy
	.literal .LCPI9_130, 263505
	.literal .LCPI9_131, 263506
	.literal .LCPI9_132, 263512
	.literal .LCPI9_133, memcpy
	.literal .LCPI9_134, 263545
	.literal .LCPI9_135, memcpy
	.literal .LCPI9_136, 263696
	.literal .LCPI9_137, memcpy
	.literal .LCPI9_138, 263752
	.literal .LCPI9_139, memcpy
	.literal .LCPI9_140, memcpy
	.literal .LCPI9_141, memcpy
	.literal .LCPI9_142, memset
	.literal .LCPI9_143, 264136
	.literal .LCPI9_144, 264128
	.literal .LCPI9_145, .Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.4
	.literal .LCPI9_146, memcpy
	.literal .LCPI9_147, 264144
	.literal .LCPI9_148, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation7numbersNtB4_10NumberText5apply
	.literal .LCPI9_149, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources13number_bounds
	.literal .LCPI9_150, memcpy
	.literal .LCPI9_151, _RNvMNtCs9Mx6SmzW0h0_12wanted_round17text_presentationNtB2_5Actor17set_number_bounds
	.literal .LCPI9_152, 34816
	.literal .LCPI9_153, 298224
	.literal .LCPI9_154, 298232
	.literal .LCPI9_155, 298228
	.literal .LCPI9_156, 298240
	.literal .LCPI9_157, 298248
	.literal .LCPI9_158, 298244
	.literal .LCPI9_159, 13832
	.literal .LCPI9_160, 13844
	.literal .LCPI9_161, 13840
	.literal .LCPI9_162, 13852
	.literal .LCPI9_163, 13848
	.literal .LCPI9_164, _RNvMs1_NtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCs3D6oIsrT79z_24wanted_text_xtensa_check
	.literal .LCPI9_165, 13836
	.section	.text.wanted_keyed_layer_init,"ax",@progbits
	.section	.text.wanted_keyed_layer_next,"ax",@progbits
	.global	wanted_keyed_layer_next
	.p2align	2
	.type	wanted_keyed_layer_next,@function
wanted_keyed_layer_next:
	entry	a1, 1792
	movi.n	a3, 0
	s32i	a3, a1, 180
	movi.n	a5, 1
	s32i	a5, a1, 176
	l32r	a8, .LCPI9_0
	s32i	a8, a1, 164
	s32i	a8, a1, 172
	movi.n	a8, 2
	s32i	a8, a1, 168
	s8i	a8, a1, 188
	movi	a8, 192
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a11, .LCPI9_1
	movi	a12, 96
	l32r	a8, .LCPI9_2
	callx8	a8
	l32r	a8, .LCPI9_5
	add.n	a9, a2, a8
	l8ui	a8, a9, 0
	bnez	a8, .LBB9_15
	l32r	a8, .LCPI9_4
	add.n	a4, a2, a8
	l8ui	a8, a4, 0
	and	a8, a8, a5
	bnez	a8, .LBB9_15
	l32r	a8, .LCPI9_3
	add.n	a10, a2, a8
	l32r	a8, .LCPI9_6
	add.n	a6, a2, a8
	l32i.n	a8, a6, 0
	movi	a7, 253
	s32i	a9, a1, 152
	s32i	a10, a1, 160
	beqi	a8, 1, .LBB9_3
	j	.LBB9_13
.LBB9_3:
	s32i	a5, a1, 156
	l32r	a8, .LCPI9_7
	add.n	a8, a2, a8
	l8ui	a12, a8, 0
	l32r	a8, .LCPI9_8
	add.n	a8, a2, a8
	l32i.n	a11, a8, 0
	movi.n	a8, 31
	s32i	a11, a1, 148
	s32i	a12, a1, 144
	bltu	a8, a12, .LBB9_10
	l32r	a8, .LCPI9_9
	mull	a8, a12, a8
	add.n	a5, a10, a8
	l32i.n	a8, a5, 4
	l32i.n	a9, a5, 0
	and	a8, a9, a8
	beqi	a8, -1, .LBB9_10
	l32r	a8, .LCPI9_10
	add.n	a8, a5, a8
	l8ui	a8, a8, 0
	bne	a8, a12, .LBB9_10
	l32r	a8, .LCPI9_11
	add.n	a8, a5, a8
	l32i.n	a8, a8, 0
	bne	a8, a11, .LBB9_10
	l32i	a8, a5, 100
	l32i	a9, a5, 96
	and	a8, a9, a8
	beqi	a8, -1, .LBB9_10
	addi	a11, a5, 96
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI9_12
	callx8	a8
	movi	a8, 728
	add.n	a8, a1, a8
	l8ui	a9, a8, 0
	movi	a8, 254
	beq	a9, a8, .LBB9_9
	j	.LBB9_72
.LBB9_9:
	movi	a8, 729
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	beqi	a8, 2, .LBB9_11
.LBB9_10:
	movi.n	a8, 1
	s8i	a8, a4, 0
.LBB9_11:
	mov.n	a4, a7
.LBB9_12:
	l32i	a5, a1, 156
	j	.LBB9_14
.LBB9_13:
	movi	a4, 254
.LBB9_14:
	movi	a8, 1680
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	movi	a9, 1312
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi	a8, 1676
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1308
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1672
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1304
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1668
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1300
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1664
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1296
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 720
	s32i	a8, a1, 444
	movi	a8, 724
	add.n	a8, a1, a8
	l16ui	a8, a8, 0
	s16i	a8, a1, 448
	movi	a8, 1616
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1568
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1620
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1572
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1624
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1576
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1628
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1580
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1632
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1584
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1636
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1588
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1640
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1592
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1644
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1596
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 288
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 151
	l32r	a8, .LCPI9_18
	callx8	a8
	movi	a8, 1512
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 1320
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 56
	l32r	a8, .LCPI9_19
	callx8	a8
	bne	a4, a7, .LBB9_16
.LBB9_15:
	movi.n	a7, 0
	mov.n	a2, a7
	retw.n
.LBB9_16:
	movi	a8, 1312
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	movi	a9, 716
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi	a8, 1308
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 712
	movi	a8, 1304
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 708
	movi	a8, 1300
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 704
	movi	a8, 1296
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 700
	l32i	a8, a1, 444
	s32i	a8, a1, 692
	l16ui	a8, a1, 448
	movi	a9, 696
	add.n	a9, a1, a9
	s16i	a8, a9, 0
	movi	a8, 1568
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 660
	movi	a8, 1572
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 664
	movi	a8, 1576
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 668
	movi	a8, 1580
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 672
	movi	a8, 1584
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 676
	movi	a8, 1588
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 680
	movi	a8, 1592
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 684
	movi	a8, 1596
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 688
	movi	a8, 509
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 288
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 151
	l32r	a8, .LCPI9_20
	callx8	a8
	movi	a8, 452
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 1512
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 56
	l32r	a8, .LCPI9_21
	callx8	a8
	movi	a8, 254
	beq	a4, a8, .LBB9_17
	j	.LBB9_49
.LBB9_17:
	l32r	a8, .LCPI9_153
	add.n	a9, a2, a8
	l32i.n	a10, a9, 0
	movi.n	a8, 0
	s32i.n	a8, a9, 0
	movi.n	a7, 1
	and	a9, a10, a7
	beqz	a9, .LBB9_29
	l32r	a9, .LCPI9_154
	add.n	a9, a2, a9
	l8ui	a9, a9, 0
	l32r	a10, .LCPI9_155
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	movi.n	a11, 31
	bltu	a11, a9, .LBB9_23
	l32r	a11, .LCPI9_9
	mull	a11, a9, a11
	l32i	a12, a1, 160
	add.n	a11, a12, a11
	l32i.n	a12, a11, 4
	l32i.n	a13, a11, 0
	and	a12, a13, a12
	beqi	a12, -1, .LBB9_23
	l32r	a12, .LCPI9_10
	add.n	a12, a11, a12
	l8ui	a12, a12, 0
	bne	a12, a9, .LBB9_23
	l32r	a12, .LCPI9_11
	add.n	a12, a11, a12
	l32i.n	a12, a12, 0
	bne	a12, a10, .LBB9_23
	l32i	a12, a11, 100
	l32i	a11, a11, 96
	and	a11, a11, a12
	bnei	a11, -1, .LBB9_29
.LBB9_23:
	movi.n	a11, 0
	l32r	a12, .LCPI9_22
	movi	a13, 1088
	j	.LBB9_25
.LBB9_24:
	add.n	a11, a11, a13
	l32r	a14, .LCPI9_152
	bne	a11, a14, .LBB9_25
	j	.LBB9_15
.LBB9_25:
	add.n	a14, a2, a11
	add.n	a15, a14, a12
	l32i.n	a6, a15, 4
	l32i.n	a15, a15, 0
	and	a15, a15, a6
	beqi	a15, -1, .LBB9_24
	l32r	a15, .LCPI9_23
	add.n	a15, a14, a15
	l8ui	a15, a15, 0
	bne	a15, a9, .LBB9_24
	l32r	a15, .LCPI9_24
	add.n	a15, a14, a15
	l32i.n	a15, a15, 0
	bne	a15, a10, .LBB9_24
	l32r	a9, .LCPI9_22
	add.n	a9, a14, a9
	movi.n	a10, -1
	s32i.n	a10, a9, 4
	s32i.n	a10, a9, 0
.LBB9_29:
	l32r	a9, .LCPI9_156
	add.n	a9, a2, a9
	l32i.n	a10, a9, 0
	s32i.n	a8, a9, 0
	and	a9, a10, a7
	beqz	a9, .LBB9_48
	l32r	a9, .LCPI9_157
	add.n	a9, a2, a9
	l8ui	a9, a9, 0
	l32r	a10, .LCPI9_158
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	l32r	a11, .LCPI9_22
	movi	a12, 1088
	j	.LBB9_32
.LBB9_31:
	add.n	a8, a8, a12
	l32r	a13, .LCPI9_152
	beq	a8, a13, .LBB9_40
.LBB9_32:
	add.n	a13, a2, a8
	add.n	a14, a13, a11
	l32i.n	a15, a14, 4
	l32i.n	a14, a14, 0
	and	a14, a14, a15
	beqi	a14, -1, .LBB9_31
	l32r	a14, .LCPI9_23
	add.n	a14, a13, a14
	l8ui	a14, a14, 0
	bne	a14, a9, .LBB9_31
	l32r	a14, .LCPI9_24
	add.n	a13, a13, a14
	l32i.n	a13, a13, 0
	bne	a13, a10, .LBB9_31
	movi.n	a8, 31
	bltu	a8, a9, .LBB9_40
	l32r	a8, .LCPI9_9
	mull	a8, a9, a8
	l32i	a11, a1, 160
	add.n	a8, a11, a8
	l32i.n	a11, a8, 4
	l32i.n	a12, a8, 0
	and	a11, a12, a11
	beqi	a11, -1, .LBB9_40
	l32r	a11, .LCPI9_10
	add.n	a11, a8, a11
	l8ui	a11, a11, 0
	bne	a11, a9, .LBB9_40
	l32r	a11, .LCPI9_11
	add.n	a11, a8, a11
	l32i.n	a11, a11, 0
	bne	a11, a10, .LBB9_40
	l32i	a11, a8, 100
	l32i	a8, a8, 96
	and	a8, a8, a11
	bnei	a8, -1, .LBB9_48
.LBB9_40:
	movi.n	a7, 0
	l32r	a8, .LCPI9_159
	movi.n	a6, 1
	movi	a11, 768
	mov.n	a12, a7
	j	.LBB9_42
.LBB9_41:
	addi	a12, a12, 24
	beq	a12, a11, .LBB9_48
.LBB9_42:
	add.n	a5, a2, a12
	add.n	a13, a5, a8
	l32i.n	a13, a13, 0
	and	a13, a13, a6
	beqz	a13, .LBB9_41
	l32r	a13, .LCPI9_160
	add.n	a13, a5, a13
	l8ui	a13, a13, 0
	bne	a13, a9, .LBB9_41
	l32r	a13, .LCPI9_161
	add.n	a13, a5, a13
	l32i.n	a13, a13, 0
	bne	a13, a10, .LBB9_41
	l32r	a8, .LCPI9_159
	add.n	a8, a5, a8
	l32i.n	a8, a8, 0
	and	a8, a8, a6
	beqz	a8, .LBB9_48
	l32r	a8, .LCPI9_162
	add.n	a8, a5, a8
	l32i.n	a13, a8, 0
	l32r	a8, .LCPI9_163
	add.n	a8, a5, a8
	l32i.n	a12, a8, 0
	l32r	a8, .LCPI9_164
	mov.n	a10, a2
	callx8	a8
	movi	a8, 255
	and	a9, a10, a8
	bne	a9, a8, .LBB9_48
	l32r	a8, .LCPI9_165
	add.n	a8, a5, a8
	movi.n	a9, 0
	s32i.n	a9, a8, 0
	l32r	a8, .LCPI9_159
	add.n	a8, a5, a8
	s32i.n	a9, a8, 0
	mov.n	a7, a6
.LBB9_48:
	mov.n	a2, a7
	retw.n
.LBB9_49:
	l32r	a9, .LCPI9_22
	movi	a10, 1088
	movi	a13, 255
	l32i	a8, a1, 144
	and	a8, a8, a13
	l32i	a14, a1, 148
	j	.LBB9_51
.LBB9_50:
	add.n	a3, a3, a10
	l32r	a11, .LCPI9_152
	bne	a3, a11, .LBB9_51
	j	.LBB9_15
.LBB9_51:
	add.n	a6, a2, a3
	add.n	a11, a6, a9
	l32i.n	a12, a11, 4
	l32i.n	a11, a11, 0
	and	a11, a11, a12
	beqi	a11, -1, .LBB9_50
	l32r	a11, .LCPI9_23
	add.n	a11, a6, a11
	l8ui	a11, a11, 0
	bne	a11, a8, .LBB9_50
	l32r	a11, .LCPI9_24
	add.n	a11, a6, a11
	l32i.n	a11, a11, 0
	bne	a11, a14, .LBB9_50
	movi.n	a9, 31
	bgeu	a9, a8, .LBB9_55
	j	.LBB9_15
.LBB9_55:
	l32r	a9, .LCPI9_9
	mull	a9, a8, a9
	l32i	a10, a1, 160
	add.n	a7, a10, a9
	l32i.n	a9, a7, 4
	l32i.n	a10, a7, 0
	and	a9, a10, a9
	bnei	a9, -1, .LBB9_56
	j	.LBB9_15
.LBB9_56:
	l32r	a9, .LCPI9_10
	add.n	a9, a7, a9
	l8ui	a9, a9, 0
	beq	a9, a8, .LBB9_57
	j	.LBB9_15
.LBB9_57:
	l32r	a8, .LCPI9_11
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	beq	a8, a14, .LBB9_58
	j	.LBB9_15
.LBB9_58:
	l32i	a8, a7, 100
	l32i	a9, a7, 96
	and	a8, a9, a8
	bnei	a8, -1, .LBB9_59
	j	.LBB9_15
.LBB9_59:
	s32i	a13, a1, 160
	l32r	a3, .LCPI9_22
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a2, a8, 0
	movi	a8, 192
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 96
	l32r	a8, .LCPI9_25
	mov.n	a10, a2
	callx8	a8
	l32r	a8, .LCPI9_26
	mov.n	a10, a2
	callx8	a8
	bnez	a10, .LBB9_60
	j	.LBB9_140
.LBB9_60:
	s32i	a3, a1, 148
	l32r	a8, .LCPI9_27
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 752
	l32r	a8, .LCPI9_28
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 744
	l32r	a8, .LCPI9_29
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 736
	l32r	a8, .LCPI9_30
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 728
	l32r	a8, .LCPI9_31
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 756
	l32r	a8, .LCPI9_32
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 748
	l32r	a8, .LCPI9_33
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 740
	l32r	a8, .LCPI9_34
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 732
	l32r	a8, .LCPI9_35
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 760
	l32r	a8, .LCPI9_36
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 764
	l32r	a8, .LCPI9_37
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 768
	l32r	a8, .LCPI9_38
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 772
	l32r	a8, .LCPI9_39
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 776
	l32r	a8, .LCPI9_40
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 780
	l32r	a8, .LCPI9_41
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 784
	l32r	a8, .LCPI9_42
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 788
	movi	a8, 448
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 144
	movi	a8, 504
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 140
	movi	a8, 1352
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 156
	movi	a8, 1356
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 92
	movi	a8, 128
	movi	a9, 1040
	add.n	a9, a1, a9
	addi	a2, a9, 0
	add.n	a10, a2, a8
	l32i	a8, a7, 400
	s32i	a8, a1, 88
	l32i	a8, a7, 404
	s32i	a8, a1, 84
	l32i	a8, a7, 416
	s32i	a8, a1, 80
	l32i	a8, a7, 420
	s32i	a8, a1, 76
	l32i	a8, a7, 408
	s32i	a8, a1, 72
	l32i	a8, a7, 412
	s32i	a8, a1, 68
	l32i	a8, a7, 456
	s32i	a8, a1, 64
	l32i	a8, a7, 460
	s32i.n	a8, a1, 60
	l32i	a8, a7, 472
	s32i.n	a8, a1, 56
	l32i	a8, a7, 476
	s32i.n	a8, a1, 52
	l32i	a8, a7, 464
	s32i.n	a8, a1, 48
	l32i	a8, a7, 468
	s32i.n	a8, a1, 44
	addmi	a11, a7, 512
	movi.n	a12, 48
	l32r	a8, .LCPI9_43
	callx8	a8
	movi	a8, 560
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 36
	movi	a8, 567
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	movi	a9, 294
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi	a8, 565
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	movi	a9, 566
	add.n	a9, a7, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	or	a8, a9, a8
	s16i	a8, a1, 292
	movi	a8, 561
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	movi	a9, 562
	add.n	a9, a7, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	or	a8, a9, a8
	movi	a9, 563
	add.n	a9, a7, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 16
	movi	a10, 564
	add.n	a10, a7, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 24
	or	a9, a10, a9
	or	a8, a9, a8
	s32i	a8, a1, 288
	movi	a8, 1526
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 40
	movi	a8, 656
	add.n	a11, a7, a8
	l32i	a8, a7, 800
	s32i.n	a8, a1, 12
	l32i	a8, a7, 804
	s32i.n	a8, a1, 4
	movi	a8, 288
	add.n	a8, a1, a8
	addi	a8, a8, 0
	s32i.n	a8, a1, 32
	addi.n	a10, a8, 7
	movi.n	a12, 56
	l32r	a8, .LCPI9_44
	callx8	a8
	l32r	a8, .LCPI9_45
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 28
	l32r	a8, .LCPI9_46
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 24
	l32r	a8, .LCPI9_47
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	s32i.n	a8, a1, 20
	l32r	a8, .LCPI9_17
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 16
	l32r	a8, .LCPI9_48
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 8
	l32r	a8, .LCPI9_49
	add.n	a8, a7, a8
	l8ui	a3, a8, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 64
	l32r	a8, .LCPI9_50
	s32i	a2, a1, 136
	mov.n	a10, a2
	callx8	a8
	l32i.n	a10, a1, 36
	l32i.n	a8, a1, 4
	movi	a9, 1164
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i.n	a8, a1, 12
	movi	a9, 1160
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i.n	a8, a1, 44
	movi	a9, 1156
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i.n	a8, a1, 48
	movi	a9, 1152
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i.n	a8, a1, 52
	movi	a9, 1148
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i.n	a8, a1, 56
	movi	a9, 1144
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i.n	a8, a1, 60
	movi	a9, 1140
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 64
	movi	a9, 1136
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 68
	movi	a9, 1124
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 72
	movi	a9, 1120
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 76
	movi	a9, 1116
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 80
	movi	a9, 1112
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 84
	movi	a9, 1108
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 88
	movi	a9, 1104
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 92
	movi	a9, 1132
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 156
	movi	a9, 1128
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	s32i	a5, a1, 156
	and	a9, a3, a5
	movi.n	a5, 0
	mov.n	a8, a10
	bne	a9, a5, .LBB9_62
	l32i	a8, a1, 156
.LBB9_62:
	l32i.n	a9, a1, 8
	bne	a9, a5, .LBB9_64
	mov.n	a8, a10
.LBB9_64:
	movi	a9, 1216
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi	a8, 177
	l32i	a9, a1, 136
	add.n	a10, a9, a8
	movi.n	a12, 63
	l32r	a8, .LCPI9_51
	l32i.n	a11, a1, 32
	callx8	a8
	l32i.n	a8, a1, 16
	movi	a9, 1292
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	l32i.n	a8, a1, 20
	movi	a9, 1291
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	l32i.n	a8, a1, 24
	movi	a9, 1290
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	l32i.n	a8, a1, 28
	movi	a9, 1289
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi	a8, 1288
	add.n	a8, a1, a8
	s8i	a3, a8, 0
	movi.n	a8, 12
	l32i	a9, a1, 156
	l32i.n	a10, a1, 40
	beq	a10, a8, .LBB9_66
	mov.n	a9, a5
.LBB9_66:
	movi	a10, 1282
	add.n	a10, a1, a10
	s8i	a9, a10, 0
	l32i	a9, a1, 140
	movi	a10, 1281
	add.n	a10, a1, a10
	s8i	a9, a10, 0
	l32i	a9, a1, 144
	movi	a10, 1280
	add.n	a10, a1, a10
	s8i	a9, a10, 0
	addi.n	a9, a4, -1
	movi.n	a10, 7
	l32i	a11, a1, 148
	bgeu	a10, a9, .LBB9_67
	j	.LBB9_141
.LBB9_67:
	add.n	a3, a6, a11
	addi	a11, a7, 96
	l32r	a10, .LCPI9_52
	addx4	a9, a9, a10
	l32i.n	a9, a9, 0
	jx	a9
.LBB9_68:
	s32i	a11, a1, 148
	l32r	a9, .LCPI9_122
	add.n	a9, a6, a9
	l8ui	a9, a9, 0
	s32i	a9, a1, 144
	movi.n	a5, 0
	movi	a9, 322
	add.n	a9, a1, a9
	s8i	a5, a9, 0
	movi.n	a9, -1
	l32i	a10, a1, 132
	xor	a9, a10, a9
	movi.n	a4, 1
	and	a9, a9, a4
	movi	a11, 321
	add.n	a11, a1, a11
	s8i	a9, a11, 0
	l32i	a9, a1, 168
	movi	a11, 320
	add.n	a11, a1, a11
	s8i	a9, a11, 0
	and	a9, a10, a4
	beq	a9, a5, .LBB9_70
	movi.n	a8, 20
.LBB9_70:
	movi	a10, 288
	add.n	a10, a1, a10
	addi	a7, a10, 0
	add.n	a8, a7, a8
	s32i.n	a4, a8, 0
	s32i	a5, a1, 312
	beq	a9, a5, .LBB9_71
	j	.LBB9_120
.LBB9_71:
	mov.n	a8, a5
	j	.LBB9_121
.LBB9_72:
	s32i	a8, a1, 136
	l32i	a8, a1, 760
	movi	a10, 1688
	add.n	a10, a1, a10
	s32i.n	a8, a10, 0
	l32i	a8, a1, 764
	movi	a10, 1692
	add.n	a10, a1, a10
	s32i.n	a8, a10, 0
	l32i	a8, a1, 768
	movi	a10, 1696
	add.n	a10, a1, a10
	s32i.n	a8, a10, 0
	l32i	a8, a1, 772
	movi	a10, 1700
	add.n	a10, a1, a10
	s32i.n	a8, a10, 0
	movi	a8, 776
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	movi	a10, 1704
	add.n	a10, a1, a10
	s8i	a8, a10, 0
	movi	a8, 782
	add.n	a8, a1, a8
	l16ui	a8, a8, 0
	movi	a10, 1036
	add.n	a10, a1, a10
	s16i	a8, a10, 0
	movi	a8, 780
	add.n	a8, a1, a8
	l16ui	a8, a8, 0
	_slli	a8, a8, 16
	s32i	a9, a1, 140
	movi	a9, 778
	add.n	a9, a1, a9
	l16ui	a9, a9, 0
	or	a8, a8, a9
	movi	a9, 1032
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 756
	s32i	a8, a1, 124
	l32i	a8, a1, 752
	s32i	a8, a1, 128
	l32i	a8, a1, 748
	s32i	a8, a1, 112
	l32i	a8, a1, 744
	s32i	a8, a1, 116
	l32i	a8, a1, 740
	s32i	a8, a1, 108
	l32i	a8, a1, 736
	s32i	a8, a1, 120
	movi	a8, 777
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 132
	l32i	a8, a1, 812
	movi	a9, 1740
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 808
	movi	a9, 1736
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 804
	movi	a9, 1732
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 800
	movi	a9, 1728
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 796
	movi	a9, 1724
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 792
	movi	a9, 1720
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 788
	movi	a9, 1716
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 784
	movi	a9, 1712
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 816
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 104
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a4, a8, 0
	addi	a11, a4, 89
	movi	a8, 1040
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a12, 151
	l32r	a8, .LCPI9_13
	callx8	a8
	movi	a8, 240
	add.n	a11, a4, a8
	movi	a8, 1416
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a12, 56
	l32r	a8, .LCPI9_14
	callx8	a8
	movi	a8, 255
	l32i	a9, a1, 140
	mov.n	a4, a9
	bne	a9, a8, .LBB9_73
	j	.LBB9_74
.LBB9_73:
	movi	a8, 1028
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 96
	movi	a8, 1024
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 100
	movi	a8, 1704
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	movi	a9, 1680
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi	a8, 1700
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1676
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1696
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1672
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1692
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1668
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1688
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1664
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1032
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 720
	movi	a8, 1036
	add.n	a8, a1, a8
	l16ui	a8, a8, 0
	movi	a9, 724
	add.n	a9, a1, a9
	s16i	a8, a9, 0
	movi	a8, 1712
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1616
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1716
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1620
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1720
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1624
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1724
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1628
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1728
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1632
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1732
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1636
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1736
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1640
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 1740
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1644
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 1040
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 151
	l32r	a8, .LCPI9_15
	callx8	a8
	movi	a8, 1320
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 1416
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 56
	l32r	a8, .LCPI9_16
	callx8	a8
	j	.LBB9_12
.LBB9_74:
	l32r	a8, .LCPI9_17
	add.n	a8, a5, a8
	l8ui	a8, a8, 0
	movi.n	a9, 0
	s32i.n	a9, a6, 0
	bnei	a8, 1, .LBB9_76
	movi.n	a8, -1
	s32i.n	a8, a5, 4
	s32i.n	a8, a5, 0
.LBB9_76:
	l32i	a4, a1, 136
	j	.LBB9_12
.LBB9_77:
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a7, a8, 0
	movi	a8, 192
	add.n	a8, a1, a8
	addi	a5, a8, 0
	movi	a4, 96
	l32r	a8, .LCPI9_76
	mov.n	a10, a7
	mov.n	a11, a5
	mov.n	a12, a4
	callx8	a8
	movi	a8, 1320
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 1040
	add.n	a8, a1, a8
	addi	a2, a8, 0
	movi.n	a14, 0
	l32r	a8, .LCPI9_77
	mov.n	a11, a3
	mov.n	a12, a2
	mov.n	a13, a7
	s32i	a14, a1, 168
	callx8	a8
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a7, a8, 0
	l32r	a8, .LCPI9_78
	mov.n	a10, a7
	mov.n	a11, a5
	mov.n	a12, a4
	callx8	a8
	movi	a8, 1416
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a14, 1
	l32r	a8, .LCPI9_79
	s32i	a3, a1, 164
	mov.n	a11, a3
	mov.n	a12, a2
	mov.n	a13, a7
	mov.n	a3, a14
	callx8	a8
	l32r	a8, .LCPI9_63
	add.n	a2, a6, a8
	l32i.n	a8, a2, 4
	l32i.n	a9, a2, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB9_78
	j	.LBB9_139
.LBB9_78:
	l32r	a8, .LCPI9_80
	add.n	a11, a6, a8
	l32i.n	a8, a11, 4
	l32r	a9, .LCPI9_81
	add.n	a12, a6, a9
	l32i.n	a9, a12, 4
	l32r	a10, .LCPI9_82
	add.n	a15, a6, a10
	l32i.n	a10, a15, 4
	l32r	a13, .LCPI9_83
	add.n	a7, a6, a13
	l32i.n	a13, a7, 4
	l32r	a14, .LCPI9_84
	add.n	a5, a6, a14
	l32i.n	a14, a5, 4
	l32i	a4, a1, 168
	s32i	a4, a1, 804
	l32i.n	a11, a11, 0
	l32i.n	a12, a12, 0
	s32i	a15, a1, 148
	l32i.n	a15, a15, 0
	s32i	a7, a1, 144
	l32i.n	a7, a7, 0
	s32i	a5, a1, 140
	l32i.n	a5, a5, 0
	s32i	a4, a1, 800
	s32i	a4, a1, 796
	s32i	a4, a1, 792
	s32i	a4, a1, 776
	s32i	a4, a1, 780
	s32i	a4, a1, 760
	s32i	a4, a1, 764
	s32i	a4, a1, 748
	s32i	a4, a1, 744
	s32i	a4, a1, 740
	s32i	a4, a1, 736
	s32i	a5, a1, 728
	s32i	a14, a1, 732
	s32i	a7, a1, 784
	s32i	a13, a1, 788
	s32i	a5, a1, 768
	s32i	a14, a1, 772
	s32i	a15, a1, 752
	s32i	a10, a1, 756
	s32i	a12, a1, 816
	s32i	a9, a1, 820
	s32i	a11, a1, 808
	s32i	a8, a1, 812
	movi	a8, 288
	add.n	a8, a1, a8
	addi	a7, a8, 0
	movi	a8, 1320
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a12, a8, 0
	l32r	a8, .LCPI9_85
	mov.n	a10, a7
	callx8	a8
	l32r	a8, .LCPI9_86
	add.n	a11, a6, a8
	movi	a8, 1512
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI9_87
	mov.n	a12, a7
	callx8	a8
	movi	a8, 1516
	add.n	a8, a1, a8
	l32i.n	a9, a8, 0
	movi	a8, 1512
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	and	a9, a8, a9
	bnei	a9, -1, .LBB9_79
	j	.LBB9_139
.LBB9_79:
	and	a8, a8, a3
	bnez	a8, .LBB9_80
	j	.LBB9_139
.LBB9_80:
	movi	a8, 1522
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	_slli	a8, a8, 8
	movi	a9, 1521
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	or	a8, a8, a9
	movi	a9, 1523
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 16
	movi	a10, 1524
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 24
	or	a9, a10, a9
	or	a8, a9, a8
	s32i	a8, a1, 136
	movi	a8, 1526
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	_slli	a8, a8, 8
	movi	a9, 1525
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	or	a8, a8, a9
	movi	a9, 1527
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 16
	or	a8, a8, a9
	s32i	a8, a1, 132
	movi	a8, 1548
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 116
	movi	a8, 1544
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 112
	movi	a8, 1520
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 108
	l32r	a8, .LCPI9_88
	add.n	a11, a6, a8
	l32i.n	a8, a11, 4
	l32r	a9, .LCPI9_89
	add.n	a12, a6, a9
	l32i.n	a9, a12, 4
	l32r	a10, .LCPI9_90
	add.n	a15, a6, a10
	l32i.n	a10, a15, 4
	l32r	a13, .LCPI9_91
	add.n	a7, a6, a13
	l32i.n	a13, a7, 4
	l32r	a14, .LCPI9_92
	add.n	a5, a6, a14
	l32i.n	a14, a5, 4
	l32i	a4, a1, 168
	s32i	a4, a1, 804
	l32i.n	a11, a11, 0
	l32i.n	a12, a12, 0
	s32i	a15, a1, 124
	l32i.n	a15, a15, 0
	s32i	a7, a1, 120
	l32i.n	a7, a7, 0
	s32i	a5, a1, 104
	l32i.n	a5, a5, 0
	s32i	a4, a1, 800
	s32i	a4, a1, 796
	s32i	a4, a1, 792
	s32i	a4, a1, 776
	s32i	a4, a1, 780
	s32i	a4, a1, 760
	s32i	a4, a1, 764
	s32i	a4, a1, 748
	s32i	a4, a1, 744
	s32i	a4, a1, 740
	s32i	a4, a1, 736
	s32i	a5, a1, 728
	s32i	a14, a1, 732
	s32i	a7, a1, 784
	s32i	a13, a1, 788
	s32i	a5, a1, 768
	s32i	a14, a1, 772
	s32i	a15, a1, 752
	s32i	a10, a1, 756
	s32i	a12, a1, 816
	s32i	a9, a1, 820
	s32i	a11, a1, 808
	s32i	a8, a1, 812
	movi	a8, 288
	add.n	a8, a1, a8
	addi	a7, a8, 0
	movi	a8, 1416
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a12, a8, 0
	l32r	a8, .LCPI9_93
	mov.n	a10, a7
	callx8	a8
	l32r	a8, .LCPI9_94
	add.n	a11, a6, a8
	movi	a8, 1512
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI9_95
	mov.n	a12, a7
	callx8	a8
	movi.n	a8, 8
	s32i	a8, a1, 128
	ssl	a8
	l32i	a8, a1, 136
	l32i	a9, a1, 132
	src	a8, a9, a8
	s32i	a8, a1, 132
	movi	a8, 1516
	add.n	a8, a1, a8
	l32i.n	a9, a8, 0
	movi	a8, 1512
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	and	a9, a8, a9
	bnei	a9, -1, .LBB9_81
	j	.LBB9_139
.LBB9_81:
	and	a8, a8, a3
	bnez	a8, .LBB9_82
	j	.LBB9_139
.LBB9_82:
	movi	a8, 1522
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 96
	movi	a8, 1521
	add.n	a8, a1, a8
	l8ui	a5, a8, 0
	movi	a8, 1523
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 92
	movi	a8, 1524
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 88
	movi	a8, 1526
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 84
	movi	a8, 1525
	add.n	a8, a1, a8
	l8ui	a4, a8, 0
	movi	a8, 1527
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 100
	movi	a8, 1548
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 80
	movi	a8, 1544
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 76
	movi	a8, 1520
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 72
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a7, a8, 0
	movi	a8, 1040
	add.n	a8, a1, a8
	addi	a12, a8, 0
	movi	a8, 192
	add.n	a8, a1, a8
	addi	a13, a8, 0
	l32r	a8, .LCPI9_96
	mov.n	a10, a7
	l32i	a11, a1, 164
	callx8	a8
	l32r	a8, .LCPI9_97
	mov.n	a10, a7
	callx8	a8
	mov.n	a7, a10
	l32r	a8, .LCPI9_98
	s32i	a11, a1, 164
	and	a8, a11, a8
	l32r	a9, .LCPI9_99
	mov.n	a11, a3
	blt	a9, a8, .LBB9_84
	l32i	a11, a1, 168
.LBB9_84:
	mov.n	a10, a3
	l32i	a12, a1, 168
	bne	a7, a12, .LBB9_86
	l32i	a10, a1, 168
.LBB9_86:
	l32i	a12, a1, 96
	_slli	a12, a12, 8
	l32i	a13, a1, 92
	_slli	a13, a13, 16
	l32i	a14, a1, 88
	_slli	a14, a14, 24
	l32i	a15, a1, 84
	_slli	a15, a15, 8
	beq	a8, a9, .LBB9_88
	mov.n	a10, a11
.LBB9_88:
	or	a11, a12, a5
	or	a13, a14, a13
	or	a14, a15, a4
	l32i	a12, a1, 100
	_slli	a15, a12, 16
	or	a5, a7, a8
	mov.n	a12, a3
	l32i	a4, a1, 168
	beq	a5, a4, .LBB9_90
	l32i	a12, a1, 168
.LBB9_90:
	or	a11, a13, a11
	or	a13, a14, a15
	xor	a8, a8, a9
	or	a8, a7, a8
	l32i	a9, a1, 168
	beq	a8, a9, .LBB9_92
	l32i	a3, a1, 168
.LBB9_92:
	or	a8, a12, a3
	or	a8, a8, a10
	l32i	a9, a1, 128
	ssl	a9
	src	a13, a13, a11
	beqz	a8, .LBB9_93
	j	.LBB9_139
.LBB9_93:
	l32i.n	a8, a2, 4
	l32i.n	a9, a2, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB9_94
	j	.LBB9_139
.LBB9_94:
	l32i	a10, a1, 160
	l32i	a8, a1, 108
	and	a8, a8, a10
	l32i	a9, a1, 136
	_slli	a9, a9, 8
	or	a3, a9, a8
	l32i	a8, a1, 72
	and	a8, a8, a10
	_slli	a9, a11, 8
	or	a12, a9, a8
	l32r	a8, .LCPI9_100
	l32i	a10, a1, 76
	l32i	a11, a1, 80
	callx8	a8
	movi.n	a4, 0
	l32r	a13, .LCPI9_101
	l32r	a8, .LCPI9_102
	mov.n	a12, a4
	callx8	a8
	l32r	a8, .LCPI9_103
	mov.n	a12, a7
	l32i	a5, a1, 164
	mov.n	a13, a5
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	l32r	a8, .LCPI9_104
	mov.n	a10, a7
	mov.n	a11, a5
	callx8	a8
	l32i	a8, a1, 148
	s32i.n	a10, a8, 0
	s32i.n	a11, a8, 4
	l32i	a8, a1, 144
	s32i.n	a4, a8, 0
	s32i.n	a4, a8, 4
	l32r	a8, .LCPI9_105
	l32i	a10, a1, 112
	l32i	a11, a1, 116
	mov.n	a12, a3
	l32i	a13, a1, 132
	callx8	a8
	l32r	a13, .LCPI9_106
	l32r	a8, .LCPI9_107
	mov.n	a12, a4
	callx8	a8
	l32r	a8, .LCPI9_108
	mov.n	a12, a7
	mov.n	a13, a5
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	l32r	a8, .LCPI9_109
	mov.n	a10, a7
	mov.n	a11, a5
	callx8	a8
	l32i	a8, a1, 124
	s32i.n	a10, a8, 0
	s32i.n	a11, a8, 4
	l32i	a8, a1, 120
	s32i.n	a4, a8, 0
	s32i.n	a4, a8, 4
	l32r	a8, .LCPI9_110
	add.n	a8, a6, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB9_95
	j	.LBB9_141
.LBB9_95:
	l32r	a8, .LCPI9_111
	add.n	a8, a6, a8
	l8ui	a8, a8, 0
	addi.n	a8, a8, -1
	l32i	a9, a1, 160
	and	a8, a8, a9
	movi.n	a9, 1
	bgeu	a9, a8, .LBB9_96
	j	.LBB9_141
.LBB9_96:
	l32r	a12, .LCPI9_112
	l32r	a13, .LCPI9_113
	l32r	a8, .LCPI9_114
	callx8	a8
	l32i	a8, a1, 124
	s32i.n	a10, a8, 0
	s32i.n	a11, a8, 4
	l32i	a9, a1, 140
	s32i.n	a4, a9, 0
	l32r	a8, .LCPI9_115
	s32i.n	a8, a9, 4
	l32i	a9, a1, 104
	s32i.n	a4, a9, 0
	s32i.n	a8, a9, 4
	movi.n	a7, 1
	mov.n	a2, a7
	retw.n
.LBB9_97:
	l32r	a8, .LCPI9_63
	add.n	a7, a6, a8
	l32i.n	a8, a7, 4
	l32i.n	a9, a7, 0
	and	a8, a9, a8
	beqi	a8, -1, .LBB9_98
	j	.LBB9_139
.LBB9_98:
	movi.n	a11, 0
	movi	a8, 856
	add.n	a8, a1, a8
	s8i	a11, a8, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a12, 72
	l32r	a8, .LCPI9_124
	callx8	a8
	l32i	a8, a1, 168
	movi	a9, 848
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi.n	a8, 1
	l32i	a9, a1, 104
	and	a9, a9, a8
	l32i	a12, a1, 128
	l32i	a13, a1, 124
	beqz	a9, .LBB9_100
	l32i	a9, a1, 120
	and	a8, a9, a8
	l32i	a12, a1, 116
	l32i	a13, a1, 112
	bnez	a8, .LBB9_100
	j	.LBB9_139
.LBB9_100:
	l32r	a8, .LCPI9_122
	add.n	a8, a6, a8
	l8ui	a14, a8, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a2, 0
	movi	a8, 172
	add.n	a8, a1, a8
	addi	a15, a8, 0
	l32r	a8, .LCPI9_125
	mov.n	a11, a2
	callx8	a8
	l32i	a9, a1, 160
	and	a8, a10, a9
	beq	a8, a9, .LBB9_101
	j	.LBB9_139
.LBB9_101:
	l32i	a8, a1, 120
	s32i.n	a8, a7, 0
	l32i	a8, a1, 108
	s32i.n	a8, a7, 4
	l32r	a8, .LCPI9_126
	add.n	a8, a6, a8
	l32i	a9, a1, 128
	s32i.n	a9, a8, 0
	l32i	a9, a1, 124
	s32i.n	a9, a8, 4
	l32r	a8, .LCPI9_127
	add.n	a8, a6, a8
	l32i	a9, a1, 116
	s32i.n	a9, a8, 0
	l32i	a9, a1, 112
	s32i.n	a9, a8, 4
	l32r	a8, .LCPI9_128
	add.n	a10, a6, a8
	movi	a8, 700
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 17
	l32r	a8, .LCPI9_129
	callx8	a8
	l32r	a8, .LCPI9_130
	add.n	a8, a6, a8
	l32i	a9, a1, 132
	s8i	a9, a8, 0
	l32r	a8, .LCPI9_131
	add.n	a8, a6, a8
	movi	a9, 692
	add.n	a9, a1, a9
	l16ui	a9, a9, 0
	s16i	a9, a8, 0
	movi	a9, 694
	add.n	a9, a1, a9
	l16ui	a9, a9, 0
	s16i	a9, a8, 2
	movi	a9, 696
	add.n	a9, a1, a9
	l16ui	a9, a9, 0
	s16i	a9, a8, 4
	l32r	a8, .LCPI9_132
	add.n	a10, a6, a8
	movi	a8, 660
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 32
	l32r	a8, .LCPI9_133
	callx8	a8
	l32r	a8, .LCPI9_116
	add.n	a8, a6, a8
	l32i	a9, a1, 104
	s8i	a9, a8, 0
	l32r	a8, .LCPI9_134
	add.n	a10, a6, a8
	movi	a8, 509
	add.n	a8, a1, a8
	addi	a3, a8, 0
	movi	a12, 151
	l32r	a8, .LCPI9_135
	mov.n	a11, a3
	callx8	a8
	l32r	a8, .LCPI9_136
	add.n	a10, a6, a8
	movi	a8, 452
	add.n	a8, a1, a8
	addi	a5, a8, 0
	movi.n	a4, 56
	l32r	a8, .LCPI9_137
	mov.n	a11, a5
	mov.n	a12, a4
	callx8	a8
	l32r	a8, .LCPI9_138
	add.n	a8, a6, a8
	l32i	a9, a1, 96
	s32i.n	a9, a8, 4
	l32i	a9, a1, 100
	s32i.n	a9, a8, 0
	l32r	a8, .LCPI9_82
	add.n	a10, a6, a8
	addi	a11, a3, 95
	l32r	a8, .LCPI9_139
	mov.n	a12, a4
	callx8	a8
	l32r	a8, .LCPI9_90
	add.n	a10, a6, a8
	l32r	a8, .LCPI9_140
	mov.n	a11, a5
	mov.n	a12, a4
	callx8	a8
	l32r	a8, .LCPI9_86
	add.n	a10, a6, a8
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 136
	l32r	a8, .LCPI9_141
	callx8	a8
	l32r	a8, .LCPI9_94
	add.n	a10, a6, a8
	movi.n	a12, 72
	l32r	a8, .LCPI9_142
	mov.n	a11, a2
	callx8	a8
	l32r	a8, .LCPI9_143
	add.n	a8, a6, a8
	s8i	a2, a8, 0
	l32r	a8, .LCPI9_144
	add.n	a8, a6, a8
	l32i	a9, a1, 168
	s8i	a9, a8, 0
	movi.n	a7, 1
	mov.n	a2, a7
	retw.n
.LBB9_102:
	l32r	a8, .LCPI9_63
	add.n	a11, a6, a8
	l32i.n	a8, a11, 4
	l32i.n	a9, a11, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB9_103
	j	.LBB9_139
.LBB9_103:
	l32r	a8, .LCPI9_116
	add.n	a8, a6, a8
	l8ui	a8, a8, 0
	beqz	a8, .LBB9_128
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a12, 88
	l32r	a8, .LCPI9_117
	callx8	a8
	movi	a8, 811
	add.n	a8, a1, a8
	l8ui	a11, a8, 0
	bltui	a11, 6, .LBB9_105
	j	.LBB9_142
.LBB9_105:
	movi	a8, 809
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	movi.n	a9, 1
	and	a9, a8, a9
	movi.n	a8, 0
	mov.n	a10, a8
	beq	a9, a8, .LBB9_106
	j	.LBB9_130
.LBB9_106:
	mov.n	a8, a10
	j	.LBB9_131
.LBB9_107:
	l32i.n	a8, a3, 0
	movi.n	a5, 1
	and	a8, a8, a5
	beqz	a8, .LBB9_139
	l32r	a8, .LCPI9_53
	add.n	a6, a6, a8
	movi	a8, 1712
	add.n	a8, a1, a8
	addi	a4, a8, 0
	movi.n	a2, 48
	l32r	a8, .LCPI9_54
	mov.n	a10, a4
	mov.n	a11, a6
	mov.n	a12, a2
	callx8	a8
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a7, a8, 0
	addi.n	a10, a7, 8
	l32r	a8, .LCPI9_55
	mov.n	a11, a6
	mov.n	a12, a2
	callx8	a8
	movi.n	a8, 0
	s32i	a8, a1, 732
	s32i	a5, a1, 728
	movi	a8, 1040
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a8, 192
	add.n	a8, a1, a8
	addi	a12, a8, 0
	l32r	a8, .LCPI9_56
	mov.n	a10, a3
	mov.n	a13, a4
	j	.LBB9_114
.LBB9_109:
	l32r	a8, .LCPI9_67
	add.n	a8, a6, a8
	l32r	a9, .LCPI9_68
	l32i.n	a10, a9, 20
	s32i.n	a10, a8, 20
	l32i.n	a10, a9, 16
	s32i.n	a10, a8, 16
	l32i.n	a10, a9, 12
	s32i.n	a10, a8, 12
	l32i.n	a10, a9, 8
	s32i.n	a10, a8, 8
	l32i.n	a10, a9, 4
	s32i.n	a10, a8, 4
	l32i.n	a9, a9, 0
	j	.LBB9_129
.LBB9_110:
	l32i.n	a8, a3, 4
	l32i.n	a9, a3, 0
	or	a8, a9, a8
	beqz	a8, .LBB9_141
	l32r	a8, .LCPI9_67
	add.n	a8, a6, a8
	l32r	a9, .LCPI9_68
	l32i.n	a10, a9, 20
	s32i.n	a10, a8, 20
	l32i.n	a10, a9, 16
	s32i.n	a10, a8, 16
	l32i.n	a10, a9, 12
	s32i.n	a10, a8, 12
	l32i.n	a10, a9, 8
	s32i.n	a10, a8, 8
	l32i.n	a10, a9, 4
	s32i.n	a10, a8, 4
	l32i.n	a9, a9, 0
	s32i.n	a9, a8, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a6, a8, 0
	movi	a8, 1040
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 256
	l32r	a8, .LCPI9_69
	mov.n	a10, a6
	callx8	a8
	movi	a8, 288
	add.n	a8, a1, a8
	addi	a7, a8, 0
	movi	a8, 192
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 96
	l32r	a8, .LCPI9_70
	mov.n	a10, a7
	callx8	a8
	movi	a8, 1416
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI9_71
	mov.n	a4, a3
	mov.n	a11, a3
	mov.n	a12, a6
	mov.n	a13, a7
	callx8	a8
	movi	a8, 1420
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1416
	add.n	a9, a1, a9
	l32i.n	a7, a9, 0
	and	a8, a7, a8
	bnei	a8, -1, .LBB9_112
	j	.LBB9_139
.LBB9_112:
	movi	a8, 1424
	add.n	a8, a1, a8
	l8ui	a6, a8, 0
	movi	a8, 1416
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi.n	a11, a8, 9
	movi	a8, 1568
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a12, 47
	l32r	a8, .LCPI9_72
	callx8	a8
	movi.n	a5, 1
	and	a8, a7, a5
	beqz	a8, .LBB9_141
	movi	a8, 288
	add.n	a8, a1, a8
	s8i	a6, a8, 0
	movi	a8, 288
	add.n	a8, a1, a8
	addi	a6, a8, 0
	or	a10, a6, a5
	movi	a8, 1568
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 47
	l32r	a8, .LCPI9_73
	callx8	a8
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a7, a8, 0
	addi.n	a10, a7, 8
	movi.n	a12, 48
	l32r	a8, .LCPI9_74
	mov.n	a11, a6
	callx8	a8
	movi.n	a8, 0
	s32i	a8, a1, 732
	s32i	a5, a1, 728
	movi	a8, 1040
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a8, 192
	add.n	a8, a1, a8
	addi	a12, a8, 0
	l32r	a8, .LCPI9_75
	mov.n	a10, a4
	mov.n	a13, a6
.LBB9_114:
	mov.n	a14, a7
	callx8	a8
	j	.LBB9_138
.LBB9_115:
	s32i	a11, a1, 148
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a2, a8, 0
	movi	a8, 1040
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 256
	l32r	a8, .LCPI9_57
	mov.n	a10, a2
	callx8	a8
	movi	a8, 288
	add.n	a8, a1, a8
	addi	a7, a8, 0
	movi	a8, 192
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 96
	l32r	a8, .LCPI9_58
	mov.n	a10, a7
	callx8	a8
	movi	a8, 1416
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI9_59
	mov.n	a11, a3
	mov.n	a12, a2
	mov.n	a13, a7
	callx8	a8
	movi	a8, 1420
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1416
	add.n	a9, a1, a9
	l32i.n	a4, a9, 0
	and	a8, a4, a8
	bnei	a8, -1, .LBB9_116
	j	.LBB9_139
.LBB9_116:
	movi	a8, 1424
	add.n	a8, a1, a8
	l8ui	a7, a8, 0
	movi	a8, 1416
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi.n	a11, a8, 9
	movi	a8, 1616
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a12, 47
	l32r	a8, .LCPI9_60
	callx8	a8
	movi.n	a5, 1
	and	a8, a4, a5
	beqz	a8, .LBB9_139
	movi.n	a8, 0
	s32i.n	a8, a3, 4
	s32i.n	a5, a3, 0
	l32r	a8, .LCPI9_53
	add.n	a8, a6, a8
	s8i	a7, a8, 0
	l32r	a8, .LCPI9_61
	add.n	a10, a6, a8
	movi	a8, 1616
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 47
	l32r	a8, .LCPI9_62
	callx8	a8
	l32r	a8, .LCPI9_63
	add.n	a8, a6, a8
	movi.n	a9, -1
	s32i.n	a9, a8, 4
	s32i.n	a9, a8, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 1040
	add.n	a8, a1, a8
	addi	a12, a8, 0
	movi	a8, 192
	add.n	a8, a1, a8
	addi	a13, a8, 0
	l32r	a8, .LCPI9_64
	mov.n	a11, a3
	callx8	a8
	l32i	a9, a1, 732
	l32i	a8, a1, 728
	and	a9, a8, a9
	bnei	a9, -1, .LBB9_118
	j	.LBB9_139
.LBB9_118:
	movi	a9, 736
	add.n	a9, a1, a9
	l8ui	a6, a9, 0
	movi	a9, 759
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	movi	a10, 1686
	add.n	a10, a1, a10
	s8i	a9, a10, 0
	movi	a9, 758
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 757
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 1684
	add.n	a10, a1, a10
	s16i	a9, a10, 0
	movi	a9, 754
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 753
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 755
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 16
	movi	a11, 756
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	movi	a10, 1680
	add.n	a10, a1, a10
	s32i.n	a9, a10, 0
	movi	a9, 750
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 749
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 751
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 16
	movi	a11, 752
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	movi	a10, 1676
	add.n	a10, a1, a10
	s32i.n	a9, a10, 0
	movi	a9, 746
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 745
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 747
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 16
	movi	a11, 748
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	movi	a10, 1672
	add.n	a10, a1, a10
	s32i.n	a9, a10, 0
	movi	a9, 742
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 741
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 743
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 16
	movi	a11, 744
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	movi	a10, 1668
	add.n	a10, a1, a10
	s32i.n	a9, a10, 0
	movi	a9, 738
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 737
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 739
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 16
	movi	a11, 740
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	movi	a10, 1664
	add.n	a10, a1, a10
	s32i.n	a9, a10, 0
	and	a8, a8, a5
	beqz	a8, .LBB9_139
	movi	a8, 1688
	add.n	a8, a1, a8
	addi	a7, a8, 0
	or	a10, a7, a5
	movi	a8, 1664
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 23
	l32r	a8, .LCPI9_65
	callx8	a8
	movi	a8, 1688
	add.n	a8, a1, a8
	s8i	a6, a8, 0
	l32r	a8, .LCPI9_66
	j	.LBB9_127
.LBB9_120:
	l32r	a8, .LCPI9_145
.LBB9_121:
	s32i	a8, a1, 304
	s32i	a5, a1, 296
	s32i	a4, a1, 292
	l32i	a8, a1, 164
	s32i	a8, a1, 288
	l32i	a8, a1, 124
	s32i	a8, a1, 748
	l32i	a8, a1, 128
	s32i	a8, a1, 744
	l32i	a8, a1, 112
	s32i	a8, a1, 740
	l32i	a8, a1, 116
	s32i	a8, a1, 736
	l32i	a8, a1, 108
	s32i	a8, a1, 732
	l32i	a8, a1, 120
	s32i	a8, a1, 728
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a2, a8, 0
	addi	a10, a2, 24
	movi	a8, 700
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 17
	l32r	a8, .LCPI9_146
	callx8	a8
	l32i	a9, a1, 132
	movi	a8, 769
	add.n	a8, a1, a8
	s8i	a9, a8, 0
	movi	a8, 692
	add.n	a8, a1, a8
	l16ui	a8, a8, 0
	movi	a10, 770
	add.n	a10, a1, a10
	s16i	a8, a10, 0
	movi	a8, 694
	add.n	a8, a1, a8
	l16ui	a8, a8, 0
	movi	a10, 772
	add.n	a10, a1, a10
	s16i	a8, a10, 0
	movi	a8, 696
	add.n	a8, a1, a8
	l16ui	a8, a8, 0
	movi	a10, 774
	add.n	a10, a1, a10
	s16i	a8, a10, 0
	l32i	a8, a1, 160
	and	a8, a9, a8
	bne	a8, a5, .LBB9_123
	mov.n	a4, a5
.LBB9_123:
	movi	a8, 136
	mull	a8, a4, a8
	add.n	a8, a6, a8
	l32r	a9, .LCPI9_147
	add.n	a10, a8, a9
	l32r	a8, .LCPI9_148
	mov.n	a11, a2
	l32i	a12, a1, 144
	mov.n	a13, a7
	callx8	a8
	l32i	a9, a1, 160
	and	a8, a10, a9
	beq	a8, a9, .LBB9_124
	j	.LBB9_139
.LBB9_124:
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 1040
	add.n	a8, a1, a8
	addi	a12, a8, 0
	movi	a8, 192
	add.n	a8, a1, a8
	addi	a13, a8, 0
	l32r	a8, .LCPI9_149
	mov.n	a11, a3
	callx8	a8
	l32i	a9, a1, 732
	l32i	a8, a1, 728
	and	a9, a8, a9
	bnei	a9, -1, .LBB9_125
	j	.LBB9_139
.LBB9_125:
	movi	a9, 736
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	movi	a10, 759
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	movi	a11, 1318
	add.n	a11, a1, a11
	s8i	a10, a11, 0
	movi	a10, 758
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 8
	movi	a11, 757
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	or	a10, a10, a11
	movi	a11, 1316
	add.n	a11, a1, a11
	s16i	a10, a11, 0
	movi	a10, 754
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 8
	movi	a11, 753
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	or	a10, a10, a11
	movi	a11, 755
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 16
	movi	a12, 756
	add.n	a12, a1, a12
	l8ui	a12, a12, 0
	_slli	a12, a12, 24
	or	a11, a12, a11
	or	a10, a11, a10
	movi	a11, 1312
	add.n	a11, a1, a11
	s32i.n	a10, a11, 0
	movi	a10, 750
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 8
	movi	a11, 749
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	or	a10, a10, a11
	movi	a11, 751
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 16
	movi	a12, 752
	add.n	a12, a1, a12
	l8ui	a12, a12, 0
	_slli	a12, a12, 24
	or	a11, a12, a11
	or	a10, a11, a10
	movi	a11, 1308
	add.n	a11, a1, a11
	s32i.n	a10, a11, 0
	movi	a10, 746
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 8
	movi	a11, 745
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	or	a10, a10, a11
	movi	a11, 747
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 16
	movi	a12, 748
	add.n	a12, a1, a12
	l8ui	a12, a12, 0
	_slli	a12, a12, 24
	or	a11, a12, a11
	or	a10, a11, a10
	movi	a11, 1304
	add.n	a11, a1, a11
	s32i.n	a10, a11, 0
	movi	a10, 742
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 8
	movi	a11, 741
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	or	a10, a10, a11
	movi	a11, 743
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 16
	movi	a12, 744
	add.n	a12, a1, a12
	l8ui	a12, a12, 0
	_slli	a12, a12, 24
	or	a11, a12, a11
	or	a10, a11, a10
	movi	a11, 1300
	add.n	a11, a1, a11
	s32i.n	a10, a11, 0
	movi	a10, 738
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 8
	movi	a11, 737
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	or	a10, a10, a11
	movi	a11, 739
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 16
	movi	a12, 740
	add.n	a12, a1, a12
	l8ui	a12, a12, 0
	_slli	a12, a12, 24
	or	a11, a12, a11
	or	a10, a11, a10
	movi	a11, 1296
	add.n	a11, a1, a11
	s32i.n	a10, a11, 0
	movi.n	a10, 1
	and	a8, a8, a10
	beqz	a8, .LBB9_141
	movi	a8, 728
	add.n	a8, a1, a8
	s8i	a9, a8, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a7, a8, 0
	or	a10, a7, a10
	movi	a8, 1296
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 23
	l32r	a8, .LCPI9_150
	callx8	a8
	l32r	a8, .LCPI9_151
.LBB9_127:
	l32i	a10, a1, 148
	mov.n	a11, a7
	callx8	a8
	j	.LBB9_138
.LBB9_128:
	l32r	a8, .LCPI9_82
	add.n	a8, a6, a8
	movi.n	a9, 0
	s32i.n	a9, a8, 12
	s32i.n	a9, a8, 8
	s32i.n	a9, a8, 4
.LBB9_129:
	s32i.n	a9, a8, 0
	j	.LBB9_141
.LBB9_130:
	l32r	a8, .LCPI9_115
.LBB9_131:
	beqz	a11, .LBB9_137
	_slli	a7, a11, 3
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi	a5, a8, 32
	beqz	a9, .LBB9_135
	l32r	a8, .LCPI9_115
	movi.n	a10, 0
	l32r	a4, .LCPI9_121
.LBB9_134:
	l32i.n	a12, a5, 0
	l32i.n	a13, a5, 4
	mov.n	a11, a8
	callx8	a4
	mov.n	a8, a11
	addi	a7, a7, -8
	addi.n	a5, a5, 8
	bnez	a7, .LBB9_134
	j	.LBB9_137
.LBB9_135:
	movi.n	a10, 0
	l32r	a4, .LCPI9_120
	mov.n	a8, a10
.LBB9_136:
	l32i.n	a12, a5, 0
	l32i.n	a13, a5, 4
	mov.n	a11, a8
	callx8	a4
	mov.n	a8, a11
	addi	a7, a7, -8
	addi.n	a5, a5, 8
	bnez	a7, .LBB9_136
.LBB9_137:
	l32r	a9, .LCPI9_94
	add.n	a9, a6, a9
	l32r	a11, .LCPI9_122
	add.n	a11, a6, a11
	l8ui	a14, a11, 0
	movi.n	a11, 1
	movi	a12, 172
	add.n	a12, a1, a12
	addi	a15, a12, 0
	l32r	a7, .LCPI9_123
	mov.n	a12, a10
	mov.n	a10, a9
	mov.n	a13, a8
	callx8	a7
.LBB9_138:
	l32i	a9, a1, 160
	and	a8, a10, a9
	beq	a8, a9, .LBB9_141
.LBB9_139:
	l32i	a5, a1, 156
.LBB9_140:
	l32i	a8, a1, 152
	s8i	a5, a8, 0
	movi.n	a7, 0
	mov.n	a2, a7
	retw.n
.LBB9_141:
	movi.n	a7, 1
	mov.n	a2, a7
	retw.n
.LBB9_142:
	movi.n	a10, 0
	movi.n	a12, 5
	l32r	a13, .LCPI9_118
	l32r	a8, .LCPI9_119
	callx8	a8
.Lfunc_end9:
	.size	wanted_keyed_layer_next, .Lfunc_end9-wanted_keyed_layer_next
	.section	.rodata.wanted_keyed_layer_next,"a",@progbits
	.p2align	2, 0x0
.LJTI9_0:
	.word	.LBB9_68
	.word	.LBB9_109
	.word	.LBB9_97
	.word	.LBB9_102
	.word	.LBB9_77
	.word	.LBB9_110
	.word	.LBB9_115
	.word	.LBB9_107

	.literal_position
	.literal .LCPI10_0, 13836
	.literal .LCPI10_1, 13832
	.literal .LCPI10_2, 14600
	.literal .LCPI10_3, 13860
	.literal .LCPI10_4, 13856
	.literal .LCPI10_5, 13884
	.literal .LCPI10_6, 13880
	.literal .LCPI10_7, 13908
	.literal .LCPI10_8, 13904
	.literal .LCPI10_9, 13932
	.literal .LCPI10_10, 13928
	.literal .LCPI10_11, 13956
	.literal .LCPI10_12, 13952
	.literal .LCPI10_13, 13980
	.literal .LCPI10_14, 13976
	.literal .LCPI10_15, 14004
	.literal .LCPI10_16, 14000
	.literal .LCPI10_17, 14028
	.literal .LCPI10_18, 14024
	.literal .LCPI10_19, 14052
	.literal .LCPI10_20, 14048
	.literal .LCPI10_21, 14076
	.literal .LCPI10_22, 14072
	.literal .LCPI10_23, 14100
	.literal .LCPI10_24, 14096
	.literal .LCPI10_25, 14124
	.literal .LCPI10_26, 14120
	.literal .LCPI10_27, 14148
	.literal .LCPI10_28, 14144
	.literal .LCPI10_29, 14172
	.literal .LCPI10_30, 14168
	.literal .LCPI10_31, 14196
	.literal .LCPI10_32, 14192
	.literal .LCPI10_33, 14220
	.literal .LCPI10_34, 14216
	.literal .LCPI10_35, 14244
	.literal .LCPI10_36, 14240
	.literal .LCPI10_37, 14268
	.literal .LCPI10_38, 14264
	.literal .LCPI10_39, 14292
	.literal .LCPI10_40, 14288
	.literal .LCPI10_41, 14316
	.literal .LCPI10_42, 14312
	.literal .LCPI10_43, 14340
	.literal .LCPI10_44, 14364
	.literal .LCPI10_45, 14360
	.literal .LCPI10_46, 14388
	.literal .LCPI10_47, 14384
	.literal .LCPI10_48, 14412
	.literal .LCPI10_49, 14408
	.literal .LCPI10_50, 14436
	.literal .LCPI10_51, 14432
	.literal .LCPI10_52, 14460
	.literal .LCPI10_53, 14456
	.literal .LCPI10_54, 14484
	.literal .LCPI10_55, 14480
	.literal .LCPI10_56, 14508
	.literal .LCPI10_57, 14504
	.literal .LCPI10_58, 14532
	.literal .LCPI10_59, 14528
	.literal .LCPI10_60, 14556
	.literal .LCPI10_61, 14552
	.literal .LCPI10_62, 14580
	.literal .LCPI10_63, 14576
	.literal .LCPI10_64, memcmp
	.literal .LCPI10_65, 13824
	.literal .LCPI10_66, 13828
	.literal .LCPI10_67, memcpy
	.literal .LCPI10_68, 298236
	.literal .LCPI10_69, 263404
	.literal .LCPI10_70, 263408
	.literal .LCPI10_71, 264496
	.literal .LCPI10_72, 265584
	.literal .LCPI10_73, 266672
	.literal .LCPI10_74, 267760
	.literal .LCPI10_75, 268848
	.literal .LCPI10_76, 269936
	.literal .LCPI10_77, 271024
	.literal .LCPI10_78, 272112
	.literal .LCPI10_79, 273200
	.literal .LCPI10_80, 274288
	.literal .LCPI10_81, 275376
	.literal .LCPI10_82, 276464
	.literal .LCPI10_83, 277552
	.literal .LCPI10_84, 278640
	.literal .LCPI10_85, 279728
	.literal .LCPI10_86, 280816
	.literal .LCPI10_87, 281904
	.literal .LCPI10_88, 282992
	.literal .LCPI10_89, 284080
	.literal .LCPI10_90, 285168
	.literal .LCPI10_91, 286256
	.literal .LCPI10_92, 287344
	.literal .LCPI10_93, 288432
	.literal .LCPI10_94, 289520
	.literal .LCPI10_95, 290608
	.literal .LCPI10_96, 291696
	.literal .LCPI10_97, 292784
	.literal .LCPI10_98, 293872
	.literal .LCPI10_99, 294960
	.literal .LCPI10_100, 296048
	.literal .LCPI10_101, 297136
	.literal .LCPI10_102, _RNvMs1_NtCs9Mx6SmzW0h0_12wanted_round12win_sequenceNtB5_11TextVariant7binding
	.literal .LCPI10_103, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources3new
	.literal .LCPI10_104, memcpy
	.literal .LCPI10_105, _RNvMNtCs9Mx6SmzW0h0_12wanted_round17text_presentationNtB2_5Actor3new
	.literal .LCPI10_106, 22340
	.literal .LCPI10_107, 22336
	.literal .LCPI10_108, 30076
	.literal .LCPI10_109, 30072
	.literal .LCPI10_110, 37812
	.literal .LCPI10_111, 37808
	.literal .LCPI10_112, 45548
	.literal .LCPI10_113, 45544
	.literal .LCPI10_114, 53284
	.literal .LCPI10_115, 53280
	.literal .LCPI10_116, 61020
	.literal .LCPI10_117, 61016
	.literal .LCPI10_118, 68752
	.literal .LCPI10_119, 76488
	.literal .LCPI10_120, 84224
	.literal .LCPI10_121, 91960
	.literal .LCPI10_122, 99696
	.literal .LCPI10_123, 107432
	.literal .LCPI10_124, 115168
	.literal .LCPI10_125, 122904
	.literal .LCPI10_126, 130640
	.literal .LCPI10_127, 138376
	.literal .LCPI10_128, 146112
	.literal .LCPI10_129, 153848
	.literal .LCPI10_130, 161584
	.literal .LCPI10_131, 169320
	.literal .LCPI10_132, 177056
	.literal .LCPI10_133, 184792
	.literal .LCPI10_134, 192528
	.literal .LCPI10_135, 200264
	.literal .LCPI10_136, 208000
	.literal .LCPI10_137, 215736
	.literal .LCPI10_138, 223472
	.literal .LCPI10_139, 231208
	.literal .LCPI10_140, 238944
	.literal .LCPI10_141, 246680
	.literal .LCPI10_142, 254416
	.literal .LCPI10_143, 263256
	.literal .LCPI10_144, 8388606
	.literal .LCPI10_145, 262184
	.literal .LCPI10_146, 263208
	.literal .LCPI10_147, -247552
	.literal .LCPI10_148, 262152
	.literal .LCPI10_149, 269880
	.literal .LCPI10_150, 269882
	.literal .LCPI10_151, 269872
	.literal .LCPI10_152, 269868
	.literal .LCPI10_153, 269864
	.literal .LCPI10_154, 7736
	.literal .LCPI10_155, 7716
	.literal .LCPI10_156, 7712
	.literal .LCPI10_157, 7728
	.literal .LCPI10_158, _RNvMNtCs9Mx6SmzW0h0_12wanted_round17text_presentationNtB2_5Actor11request_end
	.literal .LCPI10_159, _RNvMs1_NtCs9Mx6SmzW0h0_12wanted_round12win_sequenceNtB5_11TextVariant7binding
	.literal .LCPI10_160, 2147483647
	.literal .LCPI10_161, 1048575
	.literal .LCPI10_162, 2146435072
	.literal .LCPI10_163, -1048576
	.literal .LCPI10_164, 2145386496
	.literal .LCPI10_165, 262198
	.literal .LCPI10_166, 262214
	.literal .LCPI10_167, 262230
	.literal .LCPI10_168, 262246
	.literal .LCPI10_169, 262262
	.literal .LCPI10_170, 262278
	.literal .LCPI10_171, 262294
	.literal .LCPI10_172, 262310
	.literal .LCPI10_173, 262326
	.literal .LCPI10_174, 262342
	.literal .LCPI10_175, 262358
	.literal .LCPI10_176, 262374
	.literal .LCPI10_177, 262390
	.literal .LCPI10_178, 262406
	.literal .LCPI10_179, 262422
	.literal .LCPI10_180, 262438
	.literal .LCPI10_181, 262454
	.literal .LCPI10_182, 262470
	.literal .LCPI10_183, 262486
	.literal .LCPI10_184, 262502
	.literal .LCPI10_185, 262518
	.literal .LCPI10_186, 262534
	.literal .LCPI10_187, 262550
	.literal .LCPI10_188, 262566
	.literal .LCPI10_189, 262582
	.literal .LCPI10_190, 262598
	.literal .LCPI10_191, 262614
	.literal .LCPI10_192, 262630
	.literal .LCPI10_193, 262646
	.literal .LCPI10_194, 262662
	.literal .LCPI10_195, 262678
	.literal .LCPI10_196, 262694
	.literal .LCPI10_197, 262710
	.literal .LCPI10_198, 262726
	.literal .LCPI10_199, 262742
	.literal .LCPI10_200, 262758
	.literal .LCPI10_201, 262774
	.literal .LCPI10_202, 262790
	.literal .LCPI10_203, 262806
	.literal .LCPI10_204, 262822
	.literal .LCPI10_205, 262838
	.literal .LCPI10_206, 262854
	.literal .LCPI10_207, 262870
	.literal .LCPI10_208, 262886
	.literal .LCPI10_209, 262902
	.literal .LCPI10_210, 262918
	.literal .LCPI10_211, 262934
	.literal .LCPI10_212, 262950
	.literal .LCPI10_213, 262966
	.literal .LCPI10_214, 262982
	.literal .LCPI10_215, 262998
	.literal .LCPI10_216, 263014
	.literal .LCPI10_217, 263030
	.literal .LCPI10_218, 263046
	.literal .LCPI10_219, 263062
	.literal .LCPI10_220, 263078
	.literal .LCPI10_221, 263094
	.literal .LCPI10_222, 263110
	.literal .LCPI10_223, 263126
	.literal .LCPI10_224, 263142
	.literal .LCPI10_225, 263158
	.literal .LCPI10_226, 263174
	.literal .LCPI10_227, 263190
	.literal .LCPI10_228, 263206
	.literal .LCPI10_229, 65535
	.literal .LCPI10_230, 263234
	.literal .LCPI10_231, .Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.8
	.literal .LCPI10_232, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI10_233, 263212
	.literal .LCPI10_234, memcpy
	.literal .LCPI10_235, 7730
	.literal .LCPI10_236, 7720
	.literal .LCPI10_237, 7724
	.literal .LCPI10_238, memcpy
	.section	.rodata.wanted_keyed_layer_next,"a",@progbits
	.section	.text.wanted_keyed_layer_start,"ax",@progbits
	.global	wanted_keyed_layer_start
	.p2align	2
	.type	wanted_keyed_layer_start,@function
wanted_keyed_layer_start:
	entry	a1, 8912
	s32i.n	a4, a1, 56
	s32i	a3, a1, 68
	movi.n	a6, 0
	s32i	a6, a1, 92
	s32i	a6, a1, 84
	s32i	a6, a1, 76
	s32i	a6, a1, 88
	s32i	a6, a1, 80
	s32i	a6, a1, 72
	l32r	a8, .LCPI10_0
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	l32r	a9, .LCPI10_1
	add.n	a9, a2, a9
	s32i.n	a9, a1, 48
	l32i.n	a9, a9, 0
	or	a9, a9, a8
	l32r	a8, .LCPI10_2
	movi.n	a3, 1
	mov.n	a10, a6
	s32i	a2, a1, 64
	beqz	a9, .LBB10_64
	l32r	a9, .LCPI10_3
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_4
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	mov.n	a10, a3
	beqz	a9, .LBB10_64
	l32r	a9, .LCPI10_5
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_6
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_33
	l32r	a9, .LCPI10_7
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_8
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_34
	l32r	a9, .LCPI10_9
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_10
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_35
	l32r	a9, .LCPI10_11
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_12
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_36
	l32r	a9, .LCPI10_13
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_14
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_37
	l32r	a9, .LCPI10_15
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_16
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_38
	l32r	a9, .LCPI10_17
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_18
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_39
	l32r	a9, .LCPI10_19
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_20
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_40
	l32r	a9, .LCPI10_21
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_22
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_41
	l32r	a9, .LCPI10_23
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_24
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_42
	l32r	a9, .LCPI10_25
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_26
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_43
	l32r	a9, .LCPI10_27
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_28
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_44
	l32r	a9, .LCPI10_29
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_30
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_45
	l32r	a9, .LCPI10_31
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_32
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_46
	l32r	a9, .LCPI10_33
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_34
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_47
	l32r	a9, .LCPI10_35
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_36
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_48
	l32r	a9, .LCPI10_37
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_38
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_49
	l32r	a9, .LCPI10_39
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_40
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_50
	l32r	a9, .LCPI10_41
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_42
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_51
	l32r	a9, .LCPI10_43
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	addmi	a10, a2, 14336
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_52
	l32r	a9, .LCPI10_44
	l32i	a11, a1, 64
	add.n	a9, a11, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_45
	add.n	a10, a11, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_53
	l32r	a9, .LCPI10_46
	l32i	a11, a1, 64
	add.n	a9, a11, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_47
	add.n	a10, a11, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_54
	l32r	a9, .LCPI10_48
	l32i	a11, a1, 64
	add.n	a9, a11, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_49
	add.n	a10, a11, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_55
	l32r	a9, .LCPI10_50
	l32i	a11, a1, 64
	add.n	a9, a11, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_51
	add.n	a10, a11, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_56
	l32r	a9, .LCPI10_52
	l32i	a11, a1, 64
	add.n	a9, a11, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_53
	add.n	a10, a11, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_57
	l32r	a9, .LCPI10_54
	l32i	a11, a1, 64
	add.n	a9, a11, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_55
	add.n	a10, a11, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_58
	l32r	a9, .LCPI10_56
	l32i	a11, a1, 64
	add.n	a9, a11, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_57
	add.n	a10, a11, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_59
	l32r	a9, .LCPI10_58
	l32i	a11, a1, 64
	add.n	a9, a11, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_59
	add.n	a10, a11, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_60
	l32r	a9, .LCPI10_60
	l32i	a11, a1, 64
	add.n	a9, a11, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_61
	add.n	a10, a11, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_61
	l32r	a9, .LCPI10_62
	l32i	a11, a1, 64
	add.n	a9, a11, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI10_63
	add.n	a10, a11, a10
	l32i.n	a10, a10, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_62
	movi.n	a3, 0
	mov.n	a2, a3
	retw.n
.LBB10_33:
	movi.n	a10, 2
	j	.LBB10_64
.LBB10_34:
	movi.n	a10, 3
	j	.LBB10_64
.LBB10_35:
	movi.n	a10, 4
	j	.LBB10_64
.LBB10_36:
	movi.n	a10, 5
	j	.LBB10_64
.LBB10_37:
	movi.n	a10, 6
	j	.LBB10_64
.LBB10_38:
	movi.n	a10, 7
	j	.LBB10_64
.LBB10_39:
	movi.n	a10, 8
	j	.LBB10_64
.LBB10_40:
	movi.n	a10, 9
	j	.LBB10_64
.LBB10_41:
	movi.n	a10, 10
	j	.LBB10_64
.LBB10_42:
	movi.n	a10, 11
	j	.LBB10_64
.LBB10_43:
	movi.n	a10, 12
	j	.LBB10_64
.LBB10_44:
	movi.n	a10, 13
	j	.LBB10_64
.LBB10_45:
	movi.n	a10, 14
	j	.LBB10_64
.LBB10_46:
	movi.n	a10, 15
	j	.LBB10_64
.LBB10_47:
	movi.n	a10, 16
	j	.LBB10_64
.LBB10_48:
	movi.n	a10, 17
	j	.LBB10_64
.LBB10_49:
	movi.n	a10, 18
	j	.LBB10_64
.LBB10_50:
	movi.n	a10, 19
	j	.LBB10_64
.LBB10_51:
	movi.n	a10, 20
	j	.LBB10_64
.LBB10_52:
	movi.n	a10, 21
	j	.LBB10_63
.LBB10_53:
	movi.n	a10, 22
	j	.LBB10_63
.LBB10_54:
	movi.n	a10, 23
	j	.LBB10_63
.LBB10_55:
	movi.n	a10, 24
	j	.LBB10_63
.LBB10_56:
	movi.n	a10, 25
	j	.LBB10_63
.LBB10_57:
	movi.n	a10, 26
	j	.LBB10_63
.LBB10_58:
	movi.n	a10, 27
	j	.LBB10_63
.LBB10_59:
	movi.n	a10, 28
	j	.LBB10_63
.LBB10_60:
	movi.n	a10, 29
	j	.LBB10_63
.LBB10_61:
	movi.n	a10, 30
	j	.LBB10_63
.LBB10_62:
	movi.n	a10, 31
.LBB10_63:
	l32i	a2, a1, 64
.LBB10_64:
	s32i.n	a10, a1, 44
	add.n	a8, a2, a8
	s32i.n	a8, a1, 52
	l32i	a8, a1, 68
	l32i	a8, a8, 192
	s32i.n	a8, a1, 60
	movi	a15, 216
	movi	a7, 192
	l32r	a4, .LCPI10_64
	j	.LBB10_66
.LBB10_65:
	add.n	a6, a6, a15
	l32r	a8, .LCPI10_65
	beq	a6, a8, .LBB10_75
.LBB10_66:
	add.n	a5, a2, a6
	l32i.n	a8, a5, 0
	and	a8, a8, a3
	beqz	a8, .LBB10_65
	addi	a10, a5, 16
	l32i	a11, a1, 68
	mov.n	a12, a7
	mov.n	a2, a15
	callx8	a4
	mov.n	a15, a2
	l32i	a2, a1, 64
	bnez	a10, .LBB10_65
	l32i	a8, a5, 208
	l32i.n	a9, a1, 60
	bne	a8, a9, .LBB10_65
	l32i.n	a14, a5, 12
	l32i.n	a13, a5, 8
	movi.n	a3, 0
	movi.n	a8, 1
	mov.n	a9, a3
	j	.LBB10_71
.LBB10_70:
	add.n	a9, a9, a15
	l32r	a10, .LCPI10_65
	bne	a9, a10, .LBB10_71
	j	.LBB10_256
.LBB10_71:
	add.n	a10, a2, a9
	l32i.n	a11, a10, 0
	and	a11, a11, a8
	beqz	a11, .LBB10_70
	l32i.n	a11, a10, 12
	xor	a11, a11, a14
	l32i.n	a12, a10, 8
	xor	a12, a12, a13
	or	a11, a12, a11
	bnez	a11, .LBB10_70
	l32i	a8, a10, 212
	bnei	a8, -1, .LBB10_74
	j	.LBB10_256
.LBB10_74:
	s32i.n	a14, a1, 40
	s32i.n	a13, a1, 60
	addi.n	a8, a8, 1
	s32i	a8, a10, 212
	l32r	a8, .LCPI10_68
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqz	a8, .LBB10_83
	j	.LBB10_249
.LBB10_75:
	addmi	a7, a2, 13824
	l32i.n	a11, a7, 0
	addi.n	a5, a11, 1
	movi.n	a3, 0
	beq	a5, a3, .LBB10_77
	mov.n	a8, a3
	j	.LBB10_78
.LBB10_77:
	movi.n	a8, 1
.LBB10_78:
	l32r	a9, .LCPI10_66
	add.n	a9, a2, a9
	l32i.n	a12, a9, 0
	add.n	a6, a12, a8
	or	a8, a5, a6
	bnez	a8, .LBB10_79
	j	.LBB10_256
.LBB10_79:
	mov.n	a8, a3
.LBB10_80:
	add.n	a4, a2, a8
	l32i.n	a9, a4, 4
	l32i.n	a10, a4, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_82
	add.n	a8, a8, a15
	l32r	a9, .LCPI10_65
	bne	a8, a9, .LBB10_80
	j	.LBB10_256
.LBB10_82:
	s32i.n	a12, a1, 40
	s32i.n	a12, a4, 12
	s32i.n	a11, a1, 60
	s32i.n	a11, a4, 8
	movi.n	a8, 0
	s32i.n	a8, a4, 4
	movi.n	a3, 1
	s32i.n	a3, a4, 0
	addi	a10, a4, 16
	movi	a12, 196
	l32r	a8, .LCPI10_67
	l32i	a11, a1, 68
	mov.n	a2, a15
	callx8	a8
	mov.n	a15, a2
	l32i	a2, a1, 64
	s32i	a3, a4, 212
	s32i.n	a5, a7, 0
	l32r	a8, .LCPI10_66
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI10_68
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqz	a8, .LBB10_83
	j	.LBB10_249
.LBB10_83:
	l32r	a8, .LCPI10_69
	add.n	a6, a2, a8
	l8ui	a8, a6, 0
	beqz	a8, .LBB10_84
	j	.LBB10_249
.LBB10_84:
	l32r	a8, .LCPI10_70
	add.n	a5, a2, a8
	l32i.n	a8, a5, 4
	l32i.n	a9, a5, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB10_85
	j	.LBB10_117
.LBB10_85:
	l32r	a8, .LCPI10_71
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	mov.n	a4, a15
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_86
	j	.LBB10_118
.LBB10_86:
	l32r	a8, .LCPI10_72
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_87
	j	.LBB10_119
.LBB10_87:
	l32r	a8, .LCPI10_73
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_88
	j	.LBB10_120
.LBB10_88:
	l32r	a8, .LCPI10_74
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_89
	j	.LBB10_121
.LBB10_89:
	l32r	a8, .LCPI10_75
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_90
	j	.LBB10_122
.LBB10_90:
	l32r	a8, .LCPI10_76
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_91
	j	.LBB10_123
.LBB10_91:
	l32r	a8, .LCPI10_77
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_92
	j	.LBB10_124
.LBB10_92:
	l32r	a8, .LCPI10_78
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_93
	j	.LBB10_125
.LBB10_93:
	l32r	a8, .LCPI10_79
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_94
	j	.LBB10_126
.LBB10_94:
	l32r	a8, .LCPI10_80
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_95
	j	.LBB10_127
.LBB10_95:
	l32r	a8, .LCPI10_81
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_96
	j	.LBB10_128
.LBB10_96:
	l32r	a8, .LCPI10_82
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_97
	j	.LBB10_129
.LBB10_97:
	l32r	a8, .LCPI10_83
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_98
	j	.LBB10_130
.LBB10_98:
	l32r	a8, .LCPI10_84
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_99
	j	.LBB10_131
.LBB10_99:
	l32r	a8, .LCPI10_85
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_100
	j	.LBB10_132
.LBB10_100:
	l32r	a8, .LCPI10_86
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_101
	j	.LBB10_133
.LBB10_101:
	l32r	a8, .LCPI10_87
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_102
	j	.LBB10_134
.LBB10_102:
	l32r	a8, .LCPI10_88
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_103
	j	.LBB10_135
.LBB10_103:
	l32r	a8, .LCPI10_89
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_104
	j	.LBB10_136
.LBB10_104:
	l32r	a8, .LCPI10_90
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_105
	j	.LBB10_137
.LBB10_105:
	l32r	a8, .LCPI10_91
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_106
	j	.LBB10_138
.LBB10_106:
	l32r	a8, .LCPI10_92
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_107
	j	.LBB10_139
.LBB10_107:
	l32r	a8, .LCPI10_93
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_108
	j	.LBB10_140
.LBB10_108:
	l32r	a8, .LCPI10_94
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_109
	j	.LBB10_141
.LBB10_109:
	l32r	a8, .LCPI10_95
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_110
	j	.LBB10_142
.LBB10_110:
	l32r	a8, .LCPI10_96
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_111
	j	.LBB10_143
.LBB10_111:
	l32r	a8, .LCPI10_97
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_112
	j	.LBB10_144
.LBB10_112:
	l32r	a8, .LCPI10_98
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_113
	j	.LBB10_145
.LBB10_113:
	l32r	a8, .LCPI10_99
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_114
	j	.LBB10_146
.LBB10_114:
	l32r	a8, .LCPI10_100
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_115
	j	.LBB10_147
.LBB10_115:
	l32r	a8, .LCPI10_101
	l32i	a2, a1, 64
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	mov.n	a15, a4
	beqi	a8, -1, .LBB10_116
	j	.LBB10_249
.LBB10_116:
	movi.n	a3, 31
	j	.LBB10_148
.LBB10_117:
	mov.n	a4, a15
	movi.n	a3, 0
	j	.LBB10_148
.LBB10_118:
	movi.n	a3, 1
	j	.LBB10_148
.LBB10_119:
	movi.n	a3, 2
	j	.LBB10_148
.LBB10_120:
	movi.n	a3, 3
	j	.LBB10_148
.LBB10_121:
	movi.n	a3, 4
	j	.LBB10_148
.LBB10_122:
	movi.n	a3, 5
	j	.LBB10_148
.LBB10_123:
	movi.n	a3, 6
	j	.LBB10_148
.LBB10_124:
	movi.n	a3, 7
	j	.LBB10_148
.LBB10_125:
	movi.n	a3, 8
	j	.LBB10_148
.LBB10_126:
	movi.n	a3, 9
	j	.LBB10_148
.LBB10_127:
	movi.n	a3, 10
	j	.LBB10_148
.LBB10_128:
	movi.n	a3, 11
	j	.LBB10_148
.LBB10_129:
	movi.n	a3, 12
	j	.LBB10_148
.LBB10_130:
	movi.n	a3, 13
	j	.LBB10_148
.LBB10_131:
	movi.n	a3, 14
	j	.LBB10_148
.LBB10_132:
	movi.n	a3, 15
	j	.LBB10_148
.LBB10_133:
	movi.n	a3, 16
	j	.LBB10_148
.LBB10_134:
	movi.n	a3, 17
	j	.LBB10_148
.LBB10_135:
	movi.n	a3, 18
	j	.LBB10_148
.LBB10_136:
	movi.n	a3, 19
	j	.LBB10_148
.LBB10_137:
	movi.n	a3, 20
	j	.LBB10_148
.LBB10_138:
	movi.n	a3, 21
	j	.LBB10_148
.LBB10_139:
	movi.n	a3, 22
	j	.LBB10_148
.LBB10_140:
	movi.n	a3, 23
	j	.LBB10_148
.LBB10_141:
	movi.n	a3, 24
	j	.LBB10_148
.LBB10_142:
	movi.n	a3, 25
	j	.LBB10_148
.LBB10_143:
	movi.n	a3, 26
	j	.LBB10_148
.LBB10_144:
	movi.n	a3, 27
	j	.LBB10_148
.LBB10_145:
	movi.n	a3, 28
	j	.LBB10_148
.LBB10_146:
	movi.n	a3, 29
	j	.LBB10_148
.LBB10_147:
	movi.n	a3, 30
.LBB10_148:
	addi	a7, a1, 96
	movi.n	a11, 0
	l32r	a8, .LCPI10_102
	mov.n	a10, a7
	callx8	a8
	movi	a8, 1264
	add.n	a8, a1, a8
	addi	a10, a8, 0
	addi	a12, a1, 72
	l32r	a8, .LCPI10_103
	mov.n	a11, a7
	callx8	a8
	movi	a8, 1268
	add.n	a8, a1, a8
	l32i.n	a9, a8, 0
	movi	a8, 1264
	add.n	a8, a1, a8
	l32i.n	a7, a8, 0
	and	a8, a7, a9
	bnei	a8, -1, .LBB10_149
	j	.LBB10_184
.LBB10_149:
	s32i.n	a9, a1, 36
	s32i	a3, a1, 68
	movi	a8, 1272
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 32
	movi	a8, 1264
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi.n	a11, a8, 9
	movi	a8, 209
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a12, 1055
	l32r	a8, .LCPI10_104
	callx8	a8
	l8ui	a8, a6, 0
	l32i	a2, a1, 64
	mov.n	a15, a4
	bnez	a8, .LBB10_249
	movi	a8, 1264
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a4, 0
	l32r	a8, .LCPI10_105
	mov.n	a11, a4
	l32i.n	a12, a1, 56
	mov.n	a3, a15
	callx8	a8
	mov.n	a15, a3
	l32i	a2, a1, 64
	movi	a8, 1268
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1264
	add.n	a9, a1, a9
	l32i.n	a9, a9, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB10_151
	j	.LBB10_249
.LBB10_151:
	l32i.n	a9, a1, 52
	l32i.n	a8, a9, 4
	l32i.n	a9, a9, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB10_152
	j	.LBB10_217
.LBB10_152:
	l32r	a8, .LCPI10_106
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	l32r	a9, .LCPI10_107
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB10_153
	j	.LBB10_185
.LBB10_153:
	l32r	a8, .LCPI10_108
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	l32r	a9, .LCPI10_109
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB10_154
	j	.LBB10_186
.LBB10_154:
	l32r	a8, .LCPI10_110
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	l32r	a9, .LCPI10_111
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB10_155
	j	.LBB10_187
.LBB10_155:
	l32r	a8, .LCPI10_112
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	l32r	a9, .LCPI10_113
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB10_156
	j	.LBB10_188
.LBB10_156:
	l32r	a8, .LCPI10_114
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	l32r	a9, .LCPI10_115
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB10_157
	j	.LBB10_189
.LBB10_157:
	l32r	a8, .LCPI10_116
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	l32r	a9, .LCPI10_117
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB10_158
	j	.LBB10_190
.LBB10_158:
	l32r	a8, .LCPI10_118
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_159
	j	.LBB10_191
.LBB10_159:
	l32r	a8, .LCPI10_119
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_160
	j	.LBB10_192
.LBB10_160:
	l32r	a8, .LCPI10_120
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_161
	j	.LBB10_193
.LBB10_161:
	l32r	a8, .LCPI10_121
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_162
	j	.LBB10_194
.LBB10_162:
	l32r	a8, .LCPI10_122
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_163
	j	.LBB10_195
.LBB10_163:
	l32r	a8, .LCPI10_123
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_164
	j	.LBB10_196
.LBB10_164:
	l32r	a8, .LCPI10_124
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_165
	j	.LBB10_197
.LBB10_165:
	l32r	a8, .LCPI10_125
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_166
	j	.LBB10_198
.LBB10_166:
	l32r	a8, .LCPI10_126
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_167
	j	.LBB10_199
.LBB10_167:
	l32r	a8, .LCPI10_127
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_168
	j	.LBB10_200
.LBB10_168:
	l32r	a8, .LCPI10_128
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_169
	j	.LBB10_201
.LBB10_169:
	l32r	a8, .LCPI10_129
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_170
	j	.LBB10_202
.LBB10_170:
	l32r	a8, .LCPI10_130
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_171
	j	.LBB10_203
.LBB10_171:
	l32r	a8, .LCPI10_131
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_172
	j	.LBB10_204
.LBB10_172:
	l32r	a8, .LCPI10_132
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_173
	j	.LBB10_205
.LBB10_173:
	l32r	a8, .LCPI10_133
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_174
	j	.LBB10_206
.LBB10_174:
	l32r	a8, .LCPI10_134
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_175
	j	.LBB10_207
.LBB10_175:
	l32r	a8, .LCPI10_135
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_176
	j	.LBB10_208
.LBB10_176:
	l32r	a8, .LCPI10_136
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_177
	j	.LBB10_209
.LBB10_177:
	l32r	a8, .LCPI10_137
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_178
	j	.LBB10_210
.LBB10_178:
	l32r	a8, .LCPI10_138
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_179
	j	.LBB10_211
.LBB10_179:
	l32r	a8, .LCPI10_139
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_180
	j	.LBB10_212
.LBB10_180:
	l32r	a8, .LCPI10_140
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_181
	j	.LBB10_213
.LBB10_181:
	l32r	a8, .LCPI10_141
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	bnei	a8, -1, .LBB10_182
	j	.LBB10_214
.LBB10_182:
	l32r	a8, .LCPI10_142
	l32i	a2, a1, 64
	add.n	a8, a2, a8
	l32i.n	a9, a8, 4
	l32i.n	a8, a8, 0
	and	a8, a8, a9
	mov.n	a15, a3
	beqi	a8, -1, .LBB10_183
	j	.LBB10_249
.LBB10_183:
	movi.n	a4, 31
	j	.LBB10_217
.LBB10_184:
	l32i	a2, a1, 64
	mov.n	a15, a4
	j	.LBB10_249
.LBB10_185:
	movi.n	a4, 1
	j	.LBB10_217
.LBB10_186:
	movi.n	a4, 2
	j	.LBB10_217
.LBB10_187:
	movi.n	a4, 3
	j	.LBB10_217
.LBB10_188:
	movi.n	a4, 4
	j	.LBB10_217
.LBB10_189:
	movi.n	a4, 5
	j	.LBB10_217
.LBB10_190:
	movi.n	a4, 6
	j	.LBB10_217
.LBB10_191:
	movi.n	a4, 7
	j	.LBB10_217
.LBB10_192:
	movi.n	a4, 8
	j	.LBB10_217
.LBB10_193:
	movi.n	a4, 9
	j	.LBB10_217
.LBB10_194:
	movi.n	a4, 10
	j	.LBB10_217
.LBB10_195:
	movi.n	a4, 11
	j	.LBB10_217
.LBB10_196:
	movi.n	a4, 12
	j	.LBB10_216
.LBB10_197:
	movi.n	a4, 13
	j	.LBB10_215
.LBB10_198:
	movi.n	a4, 14
	j	.LBB10_215
.LBB10_199:
	movi.n	a4, 15
	j	.LBB10_215
.LBB10_200:
	movi.n	a4, 16
	j	.LBB10_215
.LBB10_201:
	movi.n	a4, 17
	j	.LBB10_215
.LBB10_202:
	movi.n	a4, 18
	j	.LBB10_215
.LBB10_203:
	movi.n	a4, 19
	j	.LBB10_215
.LBB10_204:
	movi.n	a4, 20
	j	.LBB10_215
.LBB10_205:
	movi.n	a4, 21
	j	.LBB10_215
.LBB10_206:
	movi.n	a4, 22
	j	.LBB10_215
.LBB10_207:
	movi.n	a4, 23
	j	.LBB10_215
.LBB10_208:
	movi.n	a4, 24
	j	.LBB10_215
.LBB10_209:
	movi.n	a4, 25
	j	.LBB10_215
.LBB10_210:
	movi.n	a4, 26
	j	.LBB10_215
.LBB10_211:
	movi.n	a4, 27
	j	.LBB10_215
.LBB10_212:
	movi.n	a4, 28
	j	.LBB10_215
.LBB10_213:
	movi.n	a4, 29
	j	.LBB10_215
.LBB10_214:
	movi.n	a4, 30
.LBB10_215:
	l32i	a2, a1, 64
.LBB10_216:
	mov.n	a15, a3
.LBB10_217:
	addx4	a8, a4, a2
	l32r	a9, .LCPI10_143
	add.n	a8, a8, a9
	s32i.n	a8, a1, 28
	l32i.n	a8, a8, 0
	l32r	a9, .LCPI10_144
	bgeu	a9, a8, .LBB10_218
	j	.LBB10_249
.LBB10_218:
	l32r	a9, .LCPI10_146
	add.n	a9, a2, a9
	s32i.n	a9, a1, 24
	l32i.n	a9, a9, 0
	bnei	a9, 64, .LBB10_219
	j	.LBB10_249
.LBB10_219:
	addi.n	a14, a8, 1
	l32r	a8, .LCPI10_145
	add.n	a8, a2, a8
	s32i.n	a8, a1, 12
	l32r	a9, .LCPI10_147
	l32r	a10, .LCPI10_148
	j	.LBB10_221
.LBB10_220:
	l32r	a8, .LCPI10_154
	add.n	a9, a9, a8
	beqz	a9, .LBB10_232
.LBB10_221:
	add.n	a8, a2, a9
	add.n	a11, a8, a10
	l32i.n	a12, a11, 4
	l32i.n	a11, a11, 0
	and	a11, a11, a12
	beqi	a11, -1, .LBB10_220
	l32r	a11, .LCPI10_149
	add.n	a11, a8, a11
	l8ui	a11, a11, 0
	bnei	a11, 1, .LBB10_220
	l32r	a11, .LCPI10_150
	add.n	a11, a8, a11
	l8ui	a11, a11, 0
	bnez	a11, .LBB10_220
	l32r	a11, .LCPI10_151
	add.n	a11, a8, a11
	l32i.n	a12, a11, 4
	l32i.n	a13, a1, 40
	xor	a12, a12, a13
	l32i.n	a11, a11, 0
	l32i.n	a13, a1, 60
	xor	a11, a11, a13
	or	a11, a11, a12
	bnez	a11, .LBB10_220
	l32r	a9, .LCPI10_152
	add.n	a9, a8, a9
	l8ui	a10, a9, 0
	movi.n	a9, 31
	bgeu	a9, a10, .LBB10_226
	j	.LBB10_249
.LBB10_226:
	l8ui	a9, a6, 0
	movi.n	a11, 1
	and	a9, a9, a11
	bnez	a9, .LBB10_249
	l32r	a9, .LCPI10_154
	mull	a9, a10, a9
	l32i.n	a11, a1, 52
	add.n	a9, a11, a9
	l32i.n	a11, a9, 4
	l32i.n	a12, a9, 0
	and	a11, a12, a11
	bnei	a11, -1, .LBB10_228
	j	.LBB10_249
.LBB10_228:
	l32r	a11, .LCPI10_155
	add.n	a11, a9, a11
	l8ui	a11, a11, 0
	beq	a11, a10, .LBB10_229
	j	.LBB10_249
.LBB10_229:
	l32r	a10, .LCPI10_153
	add.n	a8, a8, a10
	l32i.n	a8, a8, 0
	l32r	a10, .LCPI10_156
	add.n	a10, a9, a10
	l32i.n	a10, a10, 0
	beq	a10, a8, .LBB10_230
	j	.LBB10_249
.LBB10_230:
	l32r	a8, .LCPI10_157
	add.n	a8, a9, a8
	movi	a10, 256
	s16i	a10, a8, 0
	l32i	a8, a9, 100
	l32i	a10, a9, 96
	and	a8, a10, a8
	beqi	a8, -1, .LBB10_232
	addi	a10, a9, 96
	l32r	a8, .LCPI10_158
	mov.n	a6, a14
	callx8	a8
	mov.n	a14, a6
	mov.n	a15, a3
	l32i	a2, a1, 64
	movi	a8, 255
	and	a9, a10, a8
	beq	a9, a8, .LBB10_232
	j	.LBB10_249
.LBB10_232:
	s32i.n	a14, a1, 16
	s32i.n	a5, a1, 8
	movi	a8, 1264
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a6, 0
	l32r	a8, .LCPI10_159
	mov.n	a11, a6
	callx8	a8
	movi.n	a10, 1
	movi	a8, 1336
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	mov.n	a12, a10
	beq	a8, a6, .LBB10_234
	mov.n	a12, a6
.LBB10_234:
	l32r	a11, .LCPI10_160
	movi	a9, 1340
	add.n	a9, a1, a9
	l32i.n	a9, a9, 0
	and	a11, a9, a11
	sub	a13, a11, a12
	l32r	a15, .LCPI10_161
	mov.n	a5, a10
	bltu	a13, a15, .LBB10_238
	mov.n	a5, a6
	mov.n	a12, a10
	beq	a8, a6, .LBB10_239
.LBB10_236:
	mov.n	a14, a12
	beq	a13, a15, .LBB10_240
.LBB10_237:
	mov.n	a14, a5
	s32i.n	a4, a1, 20
	mov.n	a13, a10
	bge	a9, a6, .LBB10_241
	j	.LBB10_242
.LBB10_238:
	mov.n	a12, a10
	bne	a8, a6, .LBB10_236
.LBB10_239:
	mov.n	a12, a6
	mov.n	a14, a12
	bne	a13, a15, .LBB10_237
.LBB10_240:
	s32i.n	a4, a1, 20
	mov.n	a13, a10
	blt	a9, a6, .LBB10_242
.LBB10_241:
	mov.n	a13, a6
.LBB10_242:
	l32r	a15, .LCPI10_162
	xor	a5, a11, a15
	or	a4, a8, a5
	mov.n	a5, a10
	bne	a4, a6, .LBB10_243
	j	.LBB10_258
.LBB10_243:
	mov.n	a5, a6
	and	a4, a14, a13
	mov.n	a14, a10
	blt	a15, a11, .LBB10_244
	j	.LBB10_259
.LBB10_244:
	or	a5, a4, a5
	beq	a11, a15, .LBB10_246
.LBB10_245:
	mov.n	a12, a14
.LBB10_246:
	or	a12, a5, a12
	l32r	a14, .LCPI10_163
	add.n	a11, a11, a14
	l32r	a14, .LCPI10_164
	l32i.n	a5, a1, 20
	bltu	a11, a14, .LBB10_248
	mov.n	a10, a6
.LBB10_248:
	and	a10, a10, a13
	or	a10, a12, a10
	l32i	a2, a1, 64
	mov.n	a15, a3
	beqz	a10, .LBB10_260
.LBB10_249:
	movi.n	a3, 0
	movi.n	a9, 1
	mov.n	a10, a3
	l32i.n	a13, a1, 60
	l32i.n	a14, a1, 40
	j	.LBB10_251
.LBB10_250:
	add.n	a10, a10, a15
	l32r	a8, .LCPI10_65
	beq	a10, a8, .LBB10_256
.LBB10_251:
	add.n	a8, a2, a10
	l32i.n	a11, a8, 0
	and	a11, a11, a9
	beqz	a11, .LBB10_250
	l32i.n	a11, a8, 12
	l32i.n	a12, a8, 8
	xor	a12, a12, a13
	xor	a11, a11, a14
	or	a11, a12, a11
	bnez	a11, .LBB10_250
	l32i.n	a10, a8, 0
	and	a9, a10, a9
	beqz	a9, .LBB10_256
	l32i	a9, a8, 212
	bnei	a9, 1, .LBB10_257
	movi.n	a3, 0
	s32i.n	a3, a8, 4
	s32i.n	a3, a8, 0
	mov.n	a2, a3
	retw.n
.LBB10_256:
	mov.n	a2, a3
	retw.n
.LBB10_257:
	addi.n	a9, a9, -1
	s32i	a9, a8, 212
	mov.n	a2, a3
	retw.n
.LBB10_258:
	and	a4, a14, a13
	mov.n	a14, a10
	bge	a15, a11, .LBB10_259
	j	.LBB10_244
.LBB10_259:
	mov.n	a14, a6
	or	a5, a4, a5
	beq	a11, a15, .LBB10_396
	j	.LBB10_245
.LBB10_396:
	j	.LBB10_246
.LBB10_260:
	l32r	a10, .LCPI10_165
	add.n	a10, a2, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_261
	j	.LBB10_325
.LBB10_261:
	l32r	a10, .LCPI10_166
	add.n	a10, a2, a10
	l8ui	a10, a10, 0
	l32i.n	a14, a1, 16
	beqi	a10, 1, .LBB10_262
	j	.LBB10_327
.LBB10_262:
	l32r	a10, .LCPI10_167
	add.n	a10, a2, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_263
	j	.LBB10_328
.LBB10_263:
	l32r	a10, .LCPI10_168
	add.n	a10, a2, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_264
	j	.LBB10_329
.LBB10_264:
	l32r	a10, .LCPI10_169
	add.n	a10, a2, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_265
	j	.LBB10_330
.LBB10_265:
	l32r	a10, .LCPI10_170
	add.n	a10, a2, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_266
	j	.LBB10_331
.LBB10_266:
	l32r	a10, .LCPI10_171
	add.n	a10, a2, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_267
	j	.LBB10_337
.LBB10_267:
	l32r	a10, .LCPI10_172
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_268
	j	.LBB10_338
.LBB10_268:
	l32r	a10, .LCPI10_173
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_269
	j	.LBB10_339
.LBB10_269:
	l32r	a10, .LCPI10_174
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_270
	j	.LBB10_340
.LBB10_270:
	l32r	a10, .LCPI10_175
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_271
	j	.LBB10_341
.LBB10_271:
	l32r	a10, .LCPI10_176
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_272
	j	.LBB10_342
.LBB10_272:
	l32r	a10, .LCPI10_177
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_273
	j	.LBB10_343
.LBB10_273:
	l32r	a10, .LCPI10_178
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_274
	j	.LBB10_344
.LBB10_274:
	l32r	a10, .LCPI10_179
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_275
	j	.LBB10_345
.LBB10_275:
	l32r	a10, .LCPI10_180
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_276
	j	.LBB10_346
.LBB10_276:
	l32r	a10, .LCPI10_181
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_277
	j	.LBB10_347
.LBB10_277:
	l32r	a10, .LCPI10_182
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_278
	j	.LBB10_348
.LBB10_278:
	l32r	a10, .LCPI10_183
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_279
	j	.LBB10_349
.LBB10_279:
	l32r	a10, .LCPI10_184
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_280
	j	.LBB10_350
.LBB10_280:
	l32r	a10, .LCPI10_185
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_281
	j	.LBB10_352
.LBB10_281:
	l32r	a10, .LCPI10_186
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_282
	j	.LBB10_353
.LBB10_282:
	l32r	a10, .LCPI10_187
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_283
	j	.LBB10_354
.LBB10_283:
	l32r	a10, .LCPI10_188
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_284
	j	.LBB10_355
.LBB10_284:
	l32r	a10, .LCPI10_189
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_285
	j	.LBB10_356
.LBB10_285:
	l32r	a10, .LCPI10_190
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_286
	j	.LBB10_357
.LBB10_286:
	l32r	a10, .LCPI10_191
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_287
	j	.LBB10_358
.LBB10_287:
	l32r	a10, .LCPI10_192
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_288
	j	.LBB10_359
.LBB10_288:
	l32r	a10, .LCPI10_193
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_289
	j	.LBB10_360
.LBB10_289:
	l32r	a10, .LCPI10_194
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_290
	j	.LBB10_361
.LBB10_290:
	l32r	a10, .LCPI10_195
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_291
	j	.LBB10_362
.LBB10_291:
	l32r	a10, .LCPI10_196
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_292
	j	.LBB10_363
.LBB10_292:
	l32r	a10, .LCPI10_197
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_293
	j	.LBB10_364
.LBB10_293:
	l32r	a10, .LCPI10_198
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_294
	j	.LBB10_365
.LBB10_294:
	l32r	a10, .LCPI10_199
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_295
	j	.LBB10_366
.LBB10_295:
	l32r	a10, .LCPI10_200
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_296
	j	.LBB10_367
.LBB10_296:
	l32r	a10, .LCPI10_201
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_297
	j	.LBB10_368
.LBB10_297:
	l32r	a10, .LCPI10_202
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_298
	j	.LBB10_369
.LBB10_298:
	l32r	a10, .LCPI10_203
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_299
	j	.LBB10_370
.LBB10_299:
	l32r	a10, .LCPI10_204
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_300
	j	.LBB10_371
.LBB10_300:
	l32r	a10, .LCPI10_205
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_301
	j	.LBB10_372
.LBB10_301:
	l32r	a10, .LCPI10_206
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_302
	j	.LBB10_373
.LBB10_302:
	l32r	a10, .LCPI10_207
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_303
	j	.LBB10_374
.LBB10_303:
	l32r	a10, .LCPI10_208
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_304
	j	.LBB10_375
.LBB10_304:
	l32r	a10, .LCPI10_209
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_305
	j	.LBB10_376
.LBB10_305:
	l32r	a10, .LCPI10_210
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_306
	j	.LBB10_377
.LBB10_306:
	l32r	a10, .LCPI10_211
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_307
	j	.LBB10_378
.LBB10_307:
	l32r	a10, .LCPI10_212
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_308
	j	.LBB10_379
.LBB10_308:
	l32r	a10, .LCPI10_213
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_309
	j	.LBB10_380
.LBB10_309:
	l32r	a10, .LCPI10_214
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_310
	j	.LBB10_381
.LBB10_310:
	l32r	a10, .LCPI10_215
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_311
	j	.LBB10_382
.LBB10_311:
	l32r	a10, .LCPI10_216
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_312
	j	.LBB10_383
.LBB10_312:
	l32r	a10, .LCPI10_217
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_313
	j	.LBB10_384
.LBB10_313:
	l32r	a10, .LCPI10_218
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_314
	j	.LBB10_385
.LBB10_314:
	l32r	a10, .LCPI10_219
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_315
	j	.LBB10_386
.LBB10_315:
	l32r	a10, .LCPI10_220
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_316
	j	.LBB10_387
.LBB10_316:
	l32r	a10, .LCPI10_221
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_317
	j	.LBB10_388
.LBB10_317:
	l32r	a10, .LCPI10_222
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_318
	j	.LBB10_389
.LBB10_318:
	l32r	a10, .LCPI10_223
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_319
	j	.LBB10_390
.LBB10_319:
	l32r	a10, .LCPI10_224
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_320
	j	.LBB10_391
.LBB10_320:
	l32r	a10, .LCPI10_225
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_321
	j	.LBB10_392
.LBB10_321:
	l32r	a10, .LCPI10_226
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_322
	j	.LBB10_393
.LBB10_322:
	l32r	a10, .LCPI10_227
	l32i	a11, a1, 64
	add.n	a10, a11, a10
	l8ui	a10, a10, 0
	beqi	a10, 1, .LBB10_323
	j	.LBB10_394
.LBB10_323:
	l32r	a10, .LCPI10_228
	l32i	a2, a1, 64
	add.n	a10, a2, a10
	l8ui	a10, a10, 0
	mov.n	a15, a3
	l32i.n	a5, a1, 20
	bnez	a10, .LBB10_249
	movi.n	a11, 63
	j	.LBB10_326
.LBB10_325:
	movi.n	a11, 0
.LBB10_326:
	l32i.n	a14, a1, 16
	j	.LBB10_332
.LBB10_327:
	movi.n	a11, 1
	j	.LBB10_332
.LBB10_328:
	movi.n	a11, 2
	j	.LBB10_332
.LBB10_329:
	movi.n	a11, 3
	j	.LBB10_332
.LBB10_330:
	movi.n	a11, 4
	j	.LBB10_332
.LBB10_331:
	movi.n	a11, 5
.LBB10_332:
	_slli	a10, a5, 1
	_slli	a12, a14, 9
	or	a10, a12, a10
	_slli	a12, a11, 4
	l32i.n	a15, a1, 12
	add.n	a12, a15, a12
	movi.n	a6, 1
	s8i	a6, a12, 14
	l32r	a13, .LCPI10_229
	s16i	a13, a12, 12
	s32i.n	a10, a12, 8
	s32i.n	a9, a12, 4
	s32i.n	a8, a12, 0
	l32r	a8, .LCPI10_230
	add.n	a8, a2, a8
	l16ui	a10, a8, 0
	beq	a10, a13, .LBB10_335
	bltui	a10, 64, .LBB10_334
	j	.LBB10_351
.LBB10_334:
	_slli	a9, a10, 4
	add.n	a9, a15, a9
	s16i	a11, a9, 12
	j	.LBB10_336
.LBB10_335:
	l32r	a9, .LCPI10_233
	add.n	a9, a2, a9
	s16i	a11, a9, 0
.LBB10_336:
	l32i.n	a9, a1, 28
	l32i.n	a10, a1, 24
	s16i	a11, a8, 0
	l32i.n	a8, a10, 0
	addi.n	a8, a8, 1
	s32i.n	a8, a10, 0
	s32i.n	a14, a9, 0
	l32r	a8, .LCPI10_154
	mull	a8, a5, a8
	l32i.n	a9, a1, 52
	add.n	a3, a9, a8
	movi.n	a12, 80
	l32r	a8, .LCPI10_234
	mov.n	a10, a3
	l32i.n	a11, a1, 56
	mov.n	a2, a14
	callx8	a8
	l32r	a8, .LCPI10_235
	add.n	a8, a3, a8
	mov.n	a9, a5
	movi.n	a4, 0
	s8i	a4, a8, 0
	l32r	a8, .LCPI10_157
	add.n	a8, a3, a8
	s16i	a6, a8, 0
	l32r	a8, .LCPI10_236
	add.n	a8, a3, a8
	l32i.n	a5, a1, 60
	s32i.n	a5, a8, 0
	l32r	a8, .LCPI10_155
	add.n	a8, a3, a8
	s8i	a9, a8, 0
	l32r	a8, .LCPI10_156
	add.n	a8, a3, a8
	s32i.n	a2, a8, 0
	movi.n	a8, -1
	s32i	a8, a3, 96
	s32i	a4, a3, 80
	l32r	a9, .LCPI10_237
	add.n	a9, a3, a9
	l32i.n	a2, a1, 40
	s32i.n	a2, a9, 0
	s32i	a8, a3, 100
	s32i	a4, a3, 84
	mov.n	a3, a6
	movi	a8, 1088
	l32i	a9, a1, 68
	mull	a8, a9, a8
	l32i.n	a9, a1, 8
	add.n	a6, a9, a8
	s32i.n	a7, a6, 0
	l32i.n	a8, a1, 36
	s32i.n	a8, a6, 4
	l32i.n	a8, a1, 32
	s8i	a8, a6, 8
	addi.n	a10, a6, 9
	movi	a8, 209
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 1055
	l32r	a8, .LCPI10_238
	callx8	a8
	movi	a8, 1076
	add.n	a8, a6, a8
	s32i.n	a2, a8, 0
	movi	a8, 1072
	add.n	a8, a6, a8
	s32i.n	a5, a8, 0
	movi	a8, 1080
	add.n	a8, a6, a8
	s8i	a4, a8, 0
	movi	a8, 1068
	add.n	a8, a6, a8
	l32i.n	a11, a1, 20
	s8i	a11, a8, 0
	movi	a8, 1064
	add.n	a8, a6, a8
	l32i.n	a10, a1, 16
	s32i.n	a10, a8, 0
	movi.n	a8, 24
	l32i.n	a9, a1, 44
	mull	a8, a9, a8
	l32i.n	a9, a1, 48
	add.n	a8, a9, a8
	s32i.n	a2, a8, 20
	s32i.n	a5, a8, 16
	s32i.n	a4, a8, 4
	s32i.n	a3, a8, 0
	s8i	a11, a8, 12
	s32i.n	a10, a8, 8
	mov.n	a2, a3
	retw.n
.LBB10_337:
	movi.n	a11, 6
	j	.LBB10_395
.LBB10_338:
	movi.n	a11, 7
	j	.LBB10_395
.LBB10_339:
	movi.n	a11, 8
	j	.LBB10_395
.LBB10_340:
	movi.n	a11, 9
	j	.LBB10_395
.LBB10_341:
	movi.n	a11, 10
	j	.LBB10_395
.LBB10_342:
	movi.n	a11, 11
	j	.LBB10_395
.LBB10_343:
	movi.n	a11, 12
	j	.LBB10_395
.LBB10_344:
	movi.n	a11, 13
	j	.LBB10_395
.LBB10_345:
	movi.n	a11, 14
	j	.LBB10_395
.LBB10_346:
	movi.n	a11, 15
	j	.LBB10_395
.LBB10_347:
	movi.n	a11, 16
	j	.LBB10_395
.LBB10_348:
	movi.n	a11, 17
	j	.LBB10_395
.LBB10_349:
	movi.n	a11, 18
	j	.LBB10_395
.LBB10_350:
	movi.n	a11, 19
	j	.LBB10_395
.LBB10_351:
	movi.n	a11, 64
	l32r	a12, .LCPI10_231
	l32r	a8, .LCPI10_232
	callx8	a8
.LBB10_352:
	movi.n	a11, 20
	j	.LBB10_395
.LBB10_353:
	movi.n	a11, 21
	j	.LBB10_395
.LBB10_354:
	movi.n	a11, 22
	j	.LBB10_395
.LBB10_355:
	movi.n	a11, 23
	j	.LBB10_395
.LBB10_356:
	movi.n	a11, 24
	j	.LBB10_395
.LBB10_357:
	movi.n	a11, 25
	j	.LBB10_395
.LBB10_358:
	movi.n	a11, 26
	j	.LBB10_395
.LBB10_359:
	movi.n	a11, 27
	j	.LBB10_395
.LBB10_360:
	movi.n	a11, 28
	j	.LBB10_395
.LBB10_361:
	movi.n	a11, 29
	j	.LBB10_395
.LBB10_362:
	movi.n	a11, 30
	j	.LBB10_395
.LBB10_363:
	movi.n	a11, 31
	j	.LBB10_395
.LBB10_364:
	movi.n	a11, 32
	j	.LBB10_395
.LBB10_365:
	movi.n	a11, 33
	j	.LBB10_395
.LBB10_366:
	movi.n	a11, 34
	j	.LBB10_395
.LBB10_367:
	movi.n	a11, 35
	j	.LBB10_395
.LBB10_368:
	movi.n	a11, 36
	j	.LBB10_395
.LBB10_369:
	movi.n	a11, 37
	j	.LBB10_395
.LBB10_370:
	movi.n	a11, 38
	j	.LBB10_395
.LBB10_371:
	movi.n	a11, 39
	j	.LBB10_395
.LBB10_372:
	movi.n	a11, 40
	j	.LBB10_395
.LBB10_373:
	movi.n	a11, 41
	j	.LBB10_395
.LBB10_374:
	movi.n	a11, 42
	j	.LBB10_395
.LBB10_375:
	movi.n	a11, 43
	j	.LBB10_395
.LBB10_376:
	movi.n	a11, 44
	j	.LBB10_395
.LBB10_377:
	movi.n	a11, 45
	j	.LBB10_395
.LBB10_378:
	movi.n	a11, 46
	j	.LBB10_395
.LBB10_379:
	movi.n	a11, 47
	j	.LBB10_395
.LBB10_380:
	movi.n	a11, 48
	j	.LBB10_395
.LBB10_381:
	movi.n	a11, 49
	j	.LBB10_395
.LBB10_382:
	movi.n	a11, 50
	j	.LBB10_395
.LBB10_383:
	movi.n	a11, 51
	j	.LBB10_395
.LBB10_384:
	movi.n	a11, 52
	j	.LBB10_395
.LBB10_385:
	movi.n	a11, 53
	j	.LBB10_395
.LBB10_386:
	movi.n	a11, 54
	j	.LBB10_395
.LBB10_387:
	movi.n	a11, 55
	j	.LBB10_395
.LBB10_388:
	movi.n	a11, 56
	j	.LBB10_395
.LBB10_389:
	movi.n	a11, 57
	j	.LBB10_395
.LBB10_390:
	movi.n	a11, 58
	j	.LBB10_395
.LBB10_391:
	movi.n	a11, 59
	j	.LBB10_395
.LBB10_392:
	movi.n	a11, 60
	j	.LBB10_395
.LBB10_393:
	movi.n	a11, 61
	j	.LBB10_395
.LBB10_394:
	movi.n	a11, 62
.LBB10_395:
	l32i	a2, a1, 64
	l32i.n	a5, a1, 20
	j	.LBB10_326
.Lfunc_end10:
	.size	wanted_keyed_layer_start, .Lfunc_end10-wanted_keyed_layer_start

	.literal_position
	.literal .LCPI11_0, memcpy
	.literal .LCPI11_1, 1089470432
	.literal .LCPI11_2, __gtdf2
	.literal .LCPI11_3, __gedf2
	.literal .LCPI11_4, __fixunsdfsi
	.literal .LCPI11_5, 65535
	.literal .LCPI11_6, __floatunsidf
	.literal .LCPI11_7, __nedf2
	.literal .LCPI11_8, 33554431
	.literal .LCPI11_9, memset
	.literal .LCPI11_10, 1819047278
	.literal .LCPI11_11, 16777216
	.literal .LCPI11_12, 8388608
	.literal .LCPI11_13, 4194304
	.literal .LCPI11_14, 2097152
	.literal .LCPI11_15, 1048576
	.literal .LCPI11_16, 524288
	.literal .LCPI11_17, 262144
	.literal .LCPI11_18, 131072
	.literal .LCPI11_19, 65536
	.literal .LCPI11_20, 32768
	.literal .LCPI11_21, 16384
	.literal .LCPI11_22, 8192
	.literal .LCPI11_23, 4096
	.literal .LCPI11_24, 2048
	.literal .LCPI11_25, _RNvXNtNtNtCsl0oeNk2RCTH_4core3fmt3num3imphNtB6_7Display3fmt
	.literal .LCPI11_26, .Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.9
	.literal .LCPI11_27, .Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.0
	.literal .LCPI11_28, _RNvNtCsl0oeNk2RCTH_4core3fmt5write
	.literal .LCPI11_29, _RNvNtCsl0oeNk2RCTH_4core3fmt5write
	.literal .LCPI11_30, _RINvMNtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB3_3KeyKjc0_E6numberyECs3D6oIsrT79z_24wanted_text_xtensa_check
	.literal .LCPI11_31, _RNvMNtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB2_3KeyKjc0_E6arraysCs3D6oIsrT79z_24wanted_text_xtensa_check
	.section	.text.wanted_keyed_layer_start,"ax",@progbits
	.section	.text.wanted_native_win_key,"ax",@progbits
	.global	wanted_native_win_key
	.p2align	2
	.type	wanted_native_win_key,@function
wanted_native_win_key:
	entry	a1, 320
	mov.n	a10, a2
	movi.n	a2, 0
	s16i	a2, a1, 68
	s32i	a2, a1, 64
	s32i.n	a2, a1, 60
	l32i.n	a8, a10, 16
	movi.n	a9, 1
	s32i.n	a9, a1, 20
	and	a8, a8, a9
	mov.n	a6, a2
	beqz	a8, .LBB11_12
	s32i.n	a2, a1, 16
	s32i.n	a10, a1, 8
	addi	a11, a10, 24
	addi	a10, a1, 72
	movi.n	a12, 48
	l32r	a8, .LCPI11_0
	callx8	a8
	l8ui	a9, a1, 112
	movi.n	a8, 5
	s32i.n	a9, a1, 12
	bgeu	a8, a9, .LBB11_3
.LBB11_2:
	l32i.n	a2, a1, 16
	retw.n
.LBB11_3:
	l32i.n	a8, a1, 12
	beqz	a8, .LBB11_11
	addi	a9, a1, 60
	addi	a2, a1, 72
	movi.n	a8, 0
	s32i.n	a8, a1, 56
	l32r	a8, .LCPI11_2
	s32i.n	a8, a1, 40
	l32r	a8, .LCPI11_3
	s32i.n	a8, a1, 36
	l32r	a8, .LCPI11_4
	s32i.n	a8, a1, 32
	l32r	a8, .LCPI11_6
	s32i.n	a8, a1, 28
	l32r	a8, .LCPI11_7
	s32i.n	a8, a1, 24
	l32i.n	a6, a1, 12
	l32i.n	a3, a1, 56
.LBB11_5:
	s32i.n	a9, a1, 44
	l32i.n	a5, a2, 0
	l32i.n	a4, a2, 4
	l32r	a13, .LCPI11_1
	mov.n	a10, a5
	mov.n	a11, a4
	mov.n	a12, a3
	l32i.n	a8, a1, 40
	callx8	a8
	s32i.n	a10, a1, 52
	mov.n	a10, a5
	mov.n	a11, a4
	mov.n	a12, a3
	mov.n	a13, a3
	l32i.n	a8, a1, 36
	callx8	a8
	s32i.n	a10, a1, 48
	mov.n	a10, a5
	mov.n	a11, a4
	l32i.n	a8, a1, 32
	callx8	a8
	mov.n	a7, a3
	l32i.n	a8, a1, 48
	blt	a8, a3, .LBB11_7
	mov.n	a7, a10
.LBB11_7:
	l32r	a8, .LCPI11_5
	l32i.n	a9, a1, 56
	l32i.n	a10, a1, 52
	bge	a9, a10, .LBB11_9
	mov.n	a7, a8
.LBB11_9:
	and	a10, a7, a8
	l32i.n	a8, a1, 28
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	mov.n	a10, a5
	mov.n	a11, a4
	l32i.n	a8, a1, 24
	callx8	a8
	bnez	a10, .LBB11_2
	l32i.n	a9, a1, 44
	s16i	a7, a9, 0
	addi.n	a2, a2, 8
	addi.n	a9, a9, 2
	addi.n	a6, a6, -1
	bnez	a6, .LBB11_5
.LBB11_11:
	addi	a6, a1, 60
	l32i.n	a2, a1, 16
	l32i.n	a10, a1, 8
.LBB11_12:
	l32i	a3, a10, 96
	l32r	a8, .LCPI11_8
	bltu	a8, a3, .LBB11_16
	l32i	a8, a10, 84
	s32i.n	a8, a1, 56
	l32i	a8, a10, 80
	s32i.n	a8, a1, 52
	l8ui	a7, a10, 102
	l8ui	a2, a10, 101
	l8ui	a5, a10, 100
	addi	a10, a1, 72
	movi.n	a11, 0
	movi	a12, 196
	l32r	a8, .LCPI11_9
	mov.n	a4, a11
	callx8	a8
	bnei	a5, 1, .LBB11_17
	movi	a8, 271
	add.n	a8, a1, a8
	s8i	a2, a8, 0
	l32r	a8, .LCPI11_25
	s32i	a8, a1, 276
	movi	a8, 271
	add.n	a8, a1, a8
	addi	a8, a8, 0
	s32i	a8, a1, 272
	addi	a10, a1, 72
	l32r	a11, .LCPI11_26
	l32r	a12, .LCPI11_27
	movi	a8, 272
	add.n	a8, a1, a8
	addi	a13, a8, 0
	l32r	a8, .LCPI11_28
	callx8	a8
	mov.n	a2, a4
	bnez	a10, .LBB11_16
	l32i	a8, a1, 264
	movi	a9, 191
	bltu	a9, a8, .LBB11_16
	j	.LBB11_76
.LBB11_16:
	retw.n
.LBB11_17:
	movi.n	a8, 95
	s8i	a8, a1, 76
	l32r	a8, .LCPI11_10
	s32i	a8, a1, 72
	movi.n	a10, 49
	movi.n	a9, 48
	l32r	a11, .LCPI11_11
	mov.n	a8, a9
	bltu	a3, a11, .LBB11_19
	mov.n	a8, a10
.LBB11_19:
	s8i	a8, a1, 101
	l32r	a8, .LCPI11_12
	and	a11, a3, a8
	mov.n	a8, a9
	mov.n	a2, a4
	beq	a11, a2, .LBB11_21
	mov.n	a8, a10
.LBB11_21:
	s8i	a8, a1, 100
	l32r	a8, .LCPI11_13
	and	a11, a3, a8
	mov.n	a8, a9
	beq	a11, a2, .LBB11_23
	mov.n	a8, a10
.LBB11_23:
	s8i	a8, a1, 99
	l32r	a8, .LCPI11_14
	and	a11, a3, a8
	mov.n	a8, a9
	beq	a11, a2, .LBB11_25
	mov.n	a8, a10
.LBB11_25:
	s8i	a8, a1, 98
	l32r	a8, .LCPI11_15
	and	a11, a3, a8
	mov.n	a8, a9
	beq	a11, a2, .LBB11_27
	mov.n	a8, a10
.LBB11_27:
	s8i	a8, a1, 97
	l32r	a8, .LCPI11_16
	and	a11, a3, a8
	mov.n	a8, a9
	beq	a11, a2, .LBB11_29
	mov.n	a8, a10
.LBB11_29:
	s8i	a8, a1, 96
	l32r	a8, .LCPI11_17
	and	a11, a3, a8
	mov.n	a8, a9
	beq	a11, a2, .LBB11_31
	mov.n	a8, a10
.LBB11_31:
	s8i	a8, a1, 95
	l32r	a8, .LCPI11_18
	and	a11, a3, a8
	mov.n	a8, a9
	beq	a11, a2, .LBB11_33
	mov.n	a8, a10
.LBB11_33:
	s8i	a8, a1, 94
	l32r	a8, .LCPI11_19
	and	a11, a3, a8
	mov.n	a8, a9
	beq	a11, a2, .LBB11_35
	mov.n	a8, a10
.LBB11_35:
	s8i	a8, a1, 93
	l32r	a8, .LCPI11_20
	and	a11, a3, a8
	mov.n	a8, a9
	beq	a11, a2, .LBB11_37
	mov.n	a8, a10
.LBB11_37:
	s8i	a8, a1, 92
	l32r	a8, .LCPI11_21
	and	a11, a3, a8
	mov.n	a8, a9
	beq	a11, a2, .LBB11_39
	mov.n	a8, a10
.LBB11_39:
	s8i	a8, a1, 91
	l32r	a8, .LCPI11_22
	and	a11, a3, a8
	mov.n	a8, a9
	beq	a11, a2, .LBB11_41
	mov.n	a8, a10
.LBB11_41:
	s8i	a8, a1, 90
	l32r	a8, .LCPI11_23
	and	a11, a3, a8
	mov.n	a8, a9
	beq	a11, a2, .LBB11_43
	mov.n	a8, a10
.LBB11_43:
	s8i	a8, a1, 89
	l32r	a8, .LCPI11_24
	and	a11, a3, a8
	mov.n	a8, a9
	beq	a11, a2, .LBB11_45
	mov.n	a8, a10
.LBB11_45:
	s8i	a8, a1, 88
	movi	a8, 1024
	and	a11, a3, a8
	mov.n	a8, a9
	beq	a11, a2, .LBB11_47
	mov.n	a8, a10
.LBB11_47:
	s8i	a8, a1, 87
	movi	a8, 512
	and	a11, a3, a8
	mov.n	a8, a9
	beq	a11, a2, .LBB11_49
	mov.n	a8, a10
.LBB11_49:
	s8i	a8, a1, 86
	movi	a8, 256
	and	a11, a3, a8
	mov.n	a8, a9
	beq	a11, a2, .LBB11_51
	mov.n	a8, a10
.LBB11_51:
	s8i	a8, a1, 85
	movi	a8, 128
	and	a11, a3, a8
	mov.n	a8, a9
	beq	a11, a2, .LBB11_53
	mov.n	a8, a10
.LBB11_53:
	s8i	a8, a1, 84
	movi.n	a8, 64
	and	a11, a3, a8
	mov.n	a8, a9
	beq	a11, a2, .LBB11_55
	mov.n	a8, a10
.LBB11_55:
	s8i	a8, a1, 83
	movi.n	a8, 32
	and	a11, a3, a8
	mov.n	a8, a9
	beq	a11, a2, .LBB11_57
	mov.n	a8, a10
.LBB11_57:
	s8i	a8, a1, 82
	movi.n	a8, 16
	and	a11, a3, a8
	mov.n	a8, a9
	beq	a11, a2, .LBB11_59
	mov.n	a8, a10
.LBB11_59:
	s8i	a8, a1, 81
	movi.n	a8, 8
	and	a11, a3, a8
	mov.n	a8, a9
	beq	a11, a2, .LBB11_61
	mov.n	a8, a10
.LBB11_61:
	s8i	a8, a1, 80
	movi.n	a8, 4
	and	a12, a3, a8
	mov.n	a11, a9
	beq	a12, a2, .LBB11_63
	mov.n	a11, a10
.LBB11_63:
	s8i	a11, a1, 79
	movi.n	a11, 2
	and	a12, a3, a11
	mov.n	a11, a9
	beq	a12, a2, .LBB11_65
	mov.n	a11, a10
.LBB11_65:
	s8i	a11, a1, 78
	l32i.n	a11, a1, 20
	and	a11, a3, a11
	beq	a11, a2, .LBB11_67
	mov.n	a9, a10
.LBB11_67:
	s8i	a9, a1, 77
.LBB11_68:
	addi	a10, a1, 72
	add.n	a9, a10, a8
	movi.n	a3, 95
	s8i	a3, a9, 26
	addi	a8, a8, 27
	s32i	a8, a1, 264
	movi	a8, 271
	add.n	a8, a1, a8
	s8i	a7, a8, 0
	l32r	a8, .LCPI11_25
	s32i	a8, a1, 276
	movi	a8, 271
	add.n	a8, a1, a8
	addi	a8, a8, 0
	s32i	a8, a1, 272
	l32r	a11, .LCPI11_26
	l32r	a12, .LCPI11_27
	movi	a8, 272
	add.n	a8, a1, a8
	addi	a13, a8, 0
	l32r	a8, .LCPI11_29
	callx8	a8
	bnez	a10, .LBB11_16
	l32i	a8, a1, 264
	movi	a7, 191
	bgeu	a7, a8, .LBB11_70
	j	.LBB11_16
.LBB11_70:
	addi	a9, a1, 72
	add.n	a9, a9, a8
	s8i	a3, a9, 0
	movi	a10, 187
	bgeu	a10, a8, .LBB11_71
	j	.LBB11_16
.LBB11_71:
	addi	a11, a1, 72
	add.n	a11, a11, a8
	movi	a12, 108
	s8i	a12, a11, 4
	s8i	a12, a11, 3
	movi	a12, 117
	s8i	a12, a11, 2
	movi	a12, 110
	s8i	a12, a11, 1
	bne	a8, a10, .LBB11_72
	j	.LBB11_16
.LBB11_72:
	s8i	a3, a9, 5
	addi.n	a8, a8, 6
	s32i	a8, a1, 264
	addi	a10, a1, 72
	l32r	a8, .LCPI11_30
	l32i.n	a12, a1, 52
	l32i.n	a13, a1, 56
	callx8	a8
	movi	a5, 255
	and	a8, a10, a5
	beq	a8, a5, .LBB11_73
	j	.LBB11_16
.LBB11_73:
	l32i	a8, a1, 264
	bgeu	a7, a8, .LBB11_74
	j	.LBB11_16
.LBB11_74:
	addi	a10, a1, 72
	add.n	a9, a10, a8
	s8i	a3, a9, 0
	addi.n	a8, a8, 1
	s32i	a8, a1, 264
	l32r	a8, .LCPI11_31
	mov.n	a11, a6
	l32i.n	a12, a1, 12
	callx8	a8
	and	a8, a10, a5
	beq	a8, a5, .LBB11_75
	j	.LBB11_16
.LBB11_75:
	l32i.n	a2, a1, 20
	retw.n
.LBB11_76:
	addi	a10, a1, 72
	add.n	a10, a10, a8
	movi.n	a11, 95
	s8i	a11, a10, 0
	bne	a8, a9, .LBB11_77
	j	.LBB11_16
.LBB11_77:
	movi.n	a11, 1
	and	a12, a3, a11
	movi.n	a11, 0
	beq	a12, a11, .LBB11_79
	movi.n	a12, 49
	j	.LBB11_80
.LBB11_79:
	movi.n	a12, 48
.LBB11_80:
	s8i	a12, a10, 1
	movi	a12, 190
	mov.n	a2, a4
	bne	a8, a12, .LBB11_81
	j	.LBB11_16
.LBB11_81:
	movi.n	a12, 2
	and	a12, a3, a12
	beq	a12, a11, .LBB11_83
	movi.n	a12, 49
	j	.LBB11_84
.LBB11_83:
	movi.n	a12, 48
.LBB11_84:
	s8i	a12, a10, 2
	movi	a12, 188
	mov.n	a2, a4
	bgeu	a12, a8, .LBB11_85
	j	.LBB11_16
.LBB11_85:
	movi.n	a13, 4
	and	a13, a3, a13
	beq	a13, a11, .LBB11_87
	movi.n	a13, 49
	j	.LBB11_88
.LBB11_87:
	movi.n	a13, 48
.LBB11_88:
	s8i	a13, a10, 3
	mov.n	a2, a4
	bne	a8, a12, .LBB11_89
	j	.LBB11_16
.LBB11_89:
	movi.n	a12, 8
	and	a12, a3, a12
	beq	a12, a11, .LBB11_91
	movi.n	a12, 49
	j	.LBB11_92
.LBB11_91:
	movi.n	a12, 48
.LBB11_92:
	s8i	a12, a10, 4
	movi	a12, 186
	mov.n	a2, a4
	bgeu	a12, a8, .LBB11_93
	j	.LBB11_16
.LBB11_93:
	movi.n	a13, 16
	and	a13, a3, a13
	beq	a13, a11, .LBB11_95
	movi.n	a13, 49
	j	.LBB11_96
.LBB11_95:
	movi.n	a13, 48
.LBB11_96:
	s8i	a13, a10, 5
	mov.n	a2, a4
	bne	a8, a12, .LBB11_97
	j	.LBB11_16
.LBB11_97:
	movi.n	a12, 32
	and	a12, a3, a12
	beq	a12, a11, .LBB11_99
	movi.n	a12, 49
	j	.LBB11_100
.LBB11_99:
	movi.n	a12, 48
.LBB11_100:
	s8i	a12, a10, 6
	movi	a12, 184
	mov.n	a2, a4
	bgeu	a12, a8, .LBB11_101
	j	.LBB11_16
.LBB11_101:
	movi.n	a13, 64
	and	a13, a3, a13
	beq	a13, a11, .LBB11_103
	movi.n	a13, 49
	j	.LBB11_104
.LBB11_103:
	movi.n	a13, 48
.LBB11_104:
	s8i	a13, a10, 7
	mov.n	a2, a4
	bne	a8, a12, .LBB11_105
	j	.LBB11_16
.LBB11_105:
	movi	a12, 128
	and	a12, a3, a12
	beq	a12, a11, .LBB11_107
	movi.n	a12, 49
	j	.LBB11_108
.LBB11_107:
	movi.n	a12, 48
.LBB11_108:
	s8i	a12, a10, 8
	movi	a12, 182
	mov.n	a2, a4
	bgeu	a12, a8, .LBB11_109
	j	.LBB11_16
.LBB11_109:
	movi	a13, 256
	and	a13, a3, a13
	beq	a13, a11, .LBB11_111
	movi.n	a13, 49
	j	.LBB11_112
.LBB11_111:
	movi.n	a13, 48
.LBB11_112:
	s8i	a13, a10, 9
	mov.n	a2, a4
	bne	a8, a12, .LBB11_113
	j	.LBB11_16
.LBB11_113:
	movi	a12, 512
	and	a12, a3, a12
	beq	a12, a11, .LBB11_115
	movi.n	a12, 49
	j	.LBB11_116
.LBB11_115:
	movi.n	a12, 48
.LBB11_116:
	s8i	a12, a10, 10
	movi	a12, 180
	mov.n	a2, a4
	bgeu	a12, a8, .LBB11_117
	j	.LBB11_16
.LBB11_117:
	movi	a13, 1024
	and	a13, a3, a13
	beq	a13, a11, .LBB11_119
	movi.n	a13, 49
	j	.LBB11_120
.LBB11_119:
	movi.n	a13, 48
.LBB11_120:
	s8i	a13, a10, 11
	mov.n	a2, a4
	bne	a8, a12, .LBB11_121
	j	.LBB11_16
.LBB11_121:
	l32r	a12, .LCPI11_24
	and	a12, a3, a12
	beq	a12, a11, .LBB11_123
	movi.n	a12, 49
	j	.LBB11_124
.LBB11_123:
	movi.n	a12, 48
.LBB11_124:
	s8i	a12, a10, 12
	movi	a12, 178
	mov.n	a2, a4
	bgeu	a12, a8, .LBB11_125
	j	.LBB11_16
.LBB11_125:
	l32r	a13, .LCPI11_23
	and	a13, a3, a13
	beq	a13, a11, .LBB11_127
	movi.n	a13, 49
	j	.LBB11_128
.LBB11_127:
	movi.n	a13, 48
.LBB11_128:
	s8i	a13, a10, 13
	mov.n	a2, a4
	bne	a8, a12, .LBB11_129
	j	.LBB11_16
.LBB11_129:
	l32r	a12, .LCPI11_22
	and	a12, a3, a12
	beq	a12, a11, .LBB11_131
	movi.n	a12, 49
	j	.LBB11_132
.LBB11_131:
	movi.n	a12, 48
.LBB11_132:
	s8i	a12, a10, 14
	movi	a12, 176
	mov.n	a2, a4
	bgeu	a12, a8, .LBB11_133
	j	.LBB11_16
.LBB11_133:
	l32r	a13, .LCPI11_21
	and	a13, a3, a13
	beq	a13, a11, .LBB11_135
	movi.n	a13, 49
	j	.LBB11_136
.LBB11_135:
	movi.n	a13, 48
.LBB11_136:
	s8i	a13, a10, 15
	mov.n	a2, a4
	bne	a8, a12, .LBB11_137
	j	.LBB11_16
.LBB11_137:
	l32r	a12, .LCPI11_20
	and	a12, a3, a12
	beq	a12, a11, .LBB11_139
	movi.n	a12, 49
	j	.LBB11_140
.LBB11_139:
	movi.n	a12, 48
.LBB11_140:
	s8i	a12, a10, 16
	movi	a12, 174
	mov.n	a2, a4
	bgeu	a12, a8, .LBB11_141
	j	.LBB11_16
.LBB11_141:
	l32r	a13, .LCPI11_19
	and	a13, a3, a13
	beq	a13, a11, .LBB11_143
	movi.n	a13, 49
	j	.LBB11_144
.LBB11_143:
	movi.n	a13, 48
.LBB11_144:
	s8i	a13, a10, 17
	mov.n	a2, a4
	bne	a8, a12, .LBB11_145
	j	.LBB11_16
.LBB11_145:
	l32r	a12, .LCPI11_18
	and	a12, a3, a12
	beq	a12, a11, .LBB11_147
	movi.n	a12, 49
	j	.LBB11_148
.LBB11_147:
	movi.n	a12, 48
.LBB11_148:
	s8i	a12, a10, 18
	movi	a12, 172
	mov.n	a2, a4
	bgeu	a12, a8, .LBB11_149
	j	.LBB11_16
.LBB11_149:
	l32r	a13, .LCPI11_17
	and	a13, a3, a13
	beq	a13, a11, .LBB11_151
	movi.n	a13, 49
	j	.LBB11_152
.LBB11_151:
	movi.n	a13, 48
.LBB11_152:
	s8i	a13, a10, 19
	mov.n	a2, a4
	bne	a8, a12, .LBB11_153
	j	.LBB11_16
.LBB11_153:
	l32r	a12, .LCPI11_16
	and	a12, a3, a12
	beq	a12, a11, .LBB11_155
	movi.n	a12, 49
	j	.LBB11_156
.LBB11_155:
	movi.n	a12, 48
.LBB11_156:
	s8i	a12, a10, 20
	movi	a12, 170
	mov.n	a2, a4
	bgeu	a12, a8, .LBB11_157
	j	.LBB11_16
.LBB11_157:
	l32r	a13, .LCPI11_15
	and	a13, a3, a13
	beq	a13, a11, .LBB11_159
	movi.n	a13, 49
	j	.LBB11_160
.LBB11_159:
	movi.n	a13, 48
.LBB11_160:
	s8i	a13, a10, 21
	mov.n	a2, a4
	bne	a8, a12, .LBB11_161
	j	.LBB11_16
.LBB11_161:
	l32r	a12, .LCPI11_14
	and	a12, a3, a12
	beq	a12, a11, .LBB11_163
	movi.n	a12, 49
	j	.LBB11_164
.LBB11_163:
	movi.n	a12, 48
.LBB11_164:
	s8i	a12, a10, 22
	movi	a12, 168
	mov.n	a2, a4
	bgeu	a12, a8, .LBB11_165
	j	.LBB11_16
.LBB11_165:
	l32r	a13, .LCPI11_13
	and	a13, a3, a13
	beq	a13, a11, .LBB11_167
	movi.n	a13, 49
	j	.LBB11_168
.LBB11_167:
	movi.n	a13, 48
.LBB11_168:
	s8i	a13, a10, 23
	mov.n	a2, a4
	bne	a8, a12, .LBB11_169
	j	.LBB11_16
.LBB11_169:
	l32r	a12, .LCPI11_12
	and	a12, a3, a12
	beq	a12, a11, .LBB11_171
	movi.n	a11, 49
	j	.LBB11_172
.LBB11_171:
	movi.n	a11, 48
.LBB11_172:
	s8i	a11, a10, 24
	movi	a10, 166
	mov.n	a2, a4
	bgeu	a10, a8, .LBB11_173
	j	.LBB11_16
.LBB11_173:
	l32r	a10, .LCPI11_11
	bltu	a3, a10, .LBB11_175
	movi.n	a10, 49
	j	.LBB11_176
.LBB11_175:
	movi.n	a10, 48
.LBB11_176:
	addi	a11, a8, 25
	addi	a12, a1, 72
	add.n	a12, a12, a11
	s8i	a10, a12, 0
	mov.n	a2, a4
	bne	a11, a9, .LBB11_177
	j	.LBB11_16
.LBB11_177:
	j	.LBB11_68
.Lfunc_end11:
	.size	wanted_native_win_key, .Lfunc_end11-wanted_native_win_key

	.type	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.0,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.0:
	.asciz	"\300"
	.size	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.0, 2

	.type	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.1,@object
.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.1:
	.asciz	"/Users/xyz/Documents/Codex/2026-11-26/i-want-to-make-a-simulator/outputs/wanted-round/src/text_presentation/resources.rs"
	.size	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.1, 121

	.type	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.2,@object
	.section	.rodata..Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.2,"a",@progbits
	.p2align	3, 0x0
.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.2:
	.asciz	"\000\000\000\000\000\000\360?\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000"
	.size	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.2, 24

	.type	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.3,@object
	.section	.rodata..Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.3,"a",@progbits
	.p2align	2, 0x0
.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.3:
	.word	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.1
	.asciz	"x\000\000\000*\001\000\000/\000\000"
	.size	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.3, 16

	.type	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.4,@object
	.section	.rodata..Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.4,"a",@progbits
.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.4:
	.byte	120
	.size	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.4, 1

	.type	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.5,@object
	.section	.rodata..Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.5,"a",@progbits
.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.5:
	.byte	46
	.size	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.5, 1

	.type	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.6,@object
	.section	.rodata.cst16,"aM",@progbits,16
	.p2align	3, 0x0
.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.6:
	.asciz	"\000\000\000\000\000\000\000\000\000\000\000\000\377\377"
	.space	1
	.size	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.6, 16

	.type	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.7,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.7:
	.asciz	"/Users/xyz/Documents/Codex/2026-11-26/i-want-to-make-a-simulator/outputs/wanted-round/src/text_presentation/timers.rs"
	.size	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.7, 118

	.type	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.8,@object
	.section	.rodata..Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.8,"a",@progbits
	.p2align	2, 0x0
.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.8:
	.word	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.7
	.asciz	"u\000\000\000}\000\000\000\r\000\000"
	.size	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.8, 16

	.type	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.9,@object
	.section	.rodata..Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.9,"a",@progbits
	.p2align	2, 0x0
.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.9:
	.asciz	"\000\000\000\000\304\000\000\000\004\000\000"
	.word	_RNvXs_NtCs9Mx6SmzW0h0_12wanted_round7win_keyINtB4_3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write9write_strCs3D6oIsrT79z_24wanted_text_xtensa_check
	.word	_RNvYINtNtCs9Mx6SmzW0h0_12wanted_round7win_key3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write10write_charCs3D6oIsrT79z_24wanted_text_xtensa_check
	.word	_RNvYINtNtCs9Mx6SmzW0h0_12wanted_round7win_key3KeyKjc0_ENtNtCsl0oeNk2RCTH_4core3fmt5Write9write_fmtCs3D6oIsrT79z_24wanted_text_xtensa_check
	.size	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.9, 24

	.type	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.10,@object
	.section	.rodata..Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.10,"a",@progbits
	.p2align	3, 0x0
.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.10:
	.asciz	"\000\000\000\000\000\000\360?\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\360?\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\360?\000\000\000\000\000\000\000"
	.size	.Lanon.2d309ef033cbf92d8e3c1f9cd3f065e5.10, 96

	.ident	"rustc version 1.97.0-nightly (8ea53bcd7 2026-07-08) (1.97.0.0)"
	.section	".note.GNU-stack","",@progbits
