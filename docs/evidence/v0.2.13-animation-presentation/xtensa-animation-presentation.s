	.file	"wanted_animation_presentation_check.9c1c823790aafa4d-cgu.0"
	.literal_position
	.literal .LCPI0_0, 33912
	.literal .LCPI0_1, 33926
	.literal .LCPI0_2, 24576
	.literal .LCPI0_3, 33908
	.literal .LCPI0_4, 33904
	.literal .LCPI0_5, 33900
	.literal .LCPI0_6, 33896
	.literal .LCPI0_7, 33927
	.literal .LCPI0_8, 33925
	.literal .LCPI0_9, 33924
	.literal .LCPI0_10, 33922
	.literal .LCPI0_11, 33916
	.literal .LCPI0_12, 19980
	.literal .LCPI0_13, 19976
	.literal .LCPI0_14, 33920
	.literal .LCPI0_15, 65535
	.literal .LCPI0_16, .Lanon.f592282c2fe0f5a042c8743ac98eb923.15
	.literal .LCPI0_17, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI0_18, 13832
	.literal .LCPI0_19, .Lanon.f592282c2fe0f5a042c8743ac98eb923.14
	.literal .LCPI0_20, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI0_21, .Lanon.f592282c2fe0f5a042c8743ac98eb923.12
	.literal .LCPI0_22, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.text
	.section	.text._RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E4viewCsdoYA2e9vVBp_35wanted_animation_presentation_check,"ax",@progbits
	.p2align	2
	.type	_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E4viewCsdoYA2e9vVBp_35wanted_animation_presentation_check,@function
_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E4viewCsdoYA2e9vVBp_35wanted_animation_presentation_check:
	entry	a1, 80
	movi.n	a8, 0
	l32r	a9, .LCPI0_0
	l32r	a11, .LCPI0_1
	j	.LBB0_2
.LBB0_1:
	addi	a8, a8, 32
	l32r	a10, .LCPI0_2
	bne	a8, a10, .LBB0_2
	j	.LBB0_21
.LBB0_2:
	add.n	a10, a3, a8
	add.n	a12, a10, a11
	l8ui	a12, a12, 0
	beqi	a12, 2, .LBB0_1
	add.n	a12, a10, a9
	l32i.n	a12, a12, 0
	bne	a12, a4, .LBB0_1
	l32r	a8, .LCPI0_1
	add.n	a8, a10, a8
	l8ui	a9, a8, 0
	bnei	a9, 2, .LBB0_5
	j	.LBB0_24
.LBB0_5:
	l32r	a8, .LCPI0_3
	add.n	a8, a10, a8
	l32i.n	a8, a8, 0
	s32i.n	a8, a1, 44
	l32r	a8, .LCPI0_4
	add.n	a8, a10, a8
	l32i.n	a8, a8, 0
	s32i.n	a8, a1, 32
	l32r	a8, .LCPI0_5
	add.n	a8, a10, a8
	l32i.n	a8, a8, 0
	s32i.n	a8, a1, 40
	l32r	a8, .LCPI0_6
	add.n	a8, a10, a8
	l32i.n	a15, a8, 0
	l32r	a8, .LCPI0_7
	add.n	a8, a10, a8
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 36
	l32r	a8, .LCPI0_8
	add.n	a8, a10, a8
	l8ui	a8, a8, 0
	l32r	a11, .LCPI0_9
	add.n	a11, a10, a11
	l8ui	a7, a11, 0
	l32r	a11, .LCPI0_10
	add.n	a11, a10, a11
	l16ui	a6, a11, 0
	l32r	a11, .LCPI0_11
	add.n	a10, a10, a11
	l32i.n	a11, a10, 0
	movi.n	a10, 0
	mov.n	a5, a10
	beqz	a11, .LBB0_12
	movi	a12, 147
	bgeu	a7, a12, .LBB0_10
	_slli	a12, a7, 5
	add.n	a12, a3, a12
	l32r	a13, .LCPI0_12
	add.n	a13, a12, a13
	l32i.n	a13, a13, 0
	l32r	a14, .LCPI0_13
	add.n	a12, a12, a14
	l32i.n	a14, a12, 0
	and	a13, a14, a13
	beqi	a13, -1, .LBB0_10
	l32i.n	a12, a12, 24
	beq	a11, a12, .LBB0_11
	movi.n	a5, 0
	j	.LBB0_12
.LBB0_10:
	movi.n	a8, -1
	s32i.n	a8, a2, 4
	s32i.n	a8, a2, 0
	movi.n	a8, 3
	s8i	a8, a2, 8
	retw.n
.LBB0_11:
	movi.n	a5, 1
.LBB0_12:
	l32r	a11, .LCPI0_0
	l32r	a12, .LCPI0_1
	j	.LBB0_14
.LBB0_13:
	addi	a10, a10, 32
	l32r	a13, .LCPI0_2
	bne	a10, a13, .LBB0_14
	j	.LBB0_21
.LBB0_14:
	add.n	a13, a3, a10
	add.n	a14, a13, a12
	l8ui	a14, a14, 0
	beqi	a14, 2, .LBB0_13
	add.n	a14, a13, a11
	l32i.n	a14, a14, 0
	bne	a14, a4, .LBB0_13
	l32r	a10, .LCPI0_1
	add.n	a10, a13, a10
	l8ui	a10, a10, 0
	bnei	a10, 2, .LBB0_17
	j	.LBB0_25
.LBB0_17:
	l32r	a10, .LCPI0_14
	add.n	a10, a13, a10
	l16ui	a10, a10, 0
	l32r	a11, .LCPI0_15
	beq	a10, a11, .LBB0_22
	movi	a11, 127
	bgeu	a11, a10, .LBB0_19
	j	.LBB0_26
.LBB0_19:
	movi.n	a11, 48
	mull	a10, a10, a11
	add.n	a10, a3, a10
	l32r	a11, .LCPI0_18
	add.n	a10, a10, a11
	l32i.n	a11, a10, 0
	movi.n	a12, 1
	and	a11, a11, a12
	beqz	a11, .LBB0_21
	l32i.n	a14, a10, 8
	l32i.n	a13, a10, 12
	movi.n	a11, 24
	ssl	a11
	s32i.n	a14, a1, 8
	src	a11, a13, a14
	l8ui	a14, a10, 44
	and	a12, a14, a12
	s32i.n	a12, a1, 28
	movi.n	a12, 4
	and	a12, a14, a12
	srli	a3, a12, 2
	movi.n	a12, 2
	and	a12, a14, a12
	srli	a12, a12, 1
	s32i.n	a12, a1, 20
	l32i.n	a12, a10, 28
	s32i.n	a12, a1, 12
	l32i.n	a12, a10, 24
	s32i.n	a12, a1, 0
	l32i.n	a14, a10, 20
	l32i.n	a12, a10, 16
	s32i.n	a12, a1, 4
	l32i.n	a12, a10, 36
	s32i.n	a12, a1, 24
	l32i.n	a10, a10, 32
	s32i.n	a10, a1, 16
	srli	a10, a13, 8
	movi.n	a12, 0
	j	.LBB0_23
.LBB0_21:
	movi.n	a8, -1
	s32i.n	a8, a2, 4
	s32i.n	a8, a2, 0
	movi.n	a8, 5
	s8i	a8, a2, 8
	retw.n
.LBB0_22:
	movi.n	a3, 0
	mov.n	a12, a3
	s32i.n	a3, a1, 20
	s32i.n	a3, a1, 28
	s32i.n	a3, a1, 16
	s32i.n	a3, a1, 24
	mov.n	a11, a3
	mov.n	a10, a3
.LBB0_23:
	s8i	a11, a2, 9
	l32i.n	a13, a1, 32
	s32i	a13, a2, 64
	s32i.n	a15, a2, 56
	l32i.n	a13, a1, 16
	s32i.n	a13, a2, 48
	l32i.n	a13, a1, 0
	s32i.n	a13, a2, 40
	s32i.n	a3, a2, 32
	l32i.n	a13, a1, 4
	s32i.n	a13, a2, 24
	l32i.n	a13, a1, 20
	s32i.n	a13, a2, 16
	l32i.n	a13, a1, 28
	s32i.n	a13, a2, 0
	s8i	a7, a2, 88
	s16i	a6, a2, 78
	l32i.n	a13, a1, 36
	s8i	a13, a2, 77
	s32i	a4, a2, 72
	l32i.n	a13, a1, 8
	s8i	a13, a2, 8
	s8i	a10, a2, 13
	extui	a13, a11, 24, 8
	s8i	a13, a2, 12
	extui	a13, a11, 16, 16
	s8i	a13, a2, 11
	srli	a11, a11, 8
	s8i	a11, a2, 10
	l32i.n	a11, a1, 44
	s32i	a11, a2, 68
	l32i.n	a11, a1, 40
	s32i.n	a11, a2, 60
	l32i.n	a11, a1, 24
	s32i.n	a11, a2, 52
	l32i.n	a11, a1, 12
	s32i.n	a11, a2, 44
	s32i.n	a12, a2, 36
	s32i.n	a14, a2, 28
	s32i.n	a12, a2, 20
	s32i.n	a12, a2, 4
	movi.n	a11, 1
	and	a12, a8, a11
	s8i	a12, a2, 82
	and	a12, a5, a11
	s8i	a12, a2, 80
	and	a9, a9, a11
	s8i	a9, a2, 76
	srli	a9, a10, 8
	s8i	a9, a2, 14
	extui	a9, a10, 16, 16
	s8i	a9, a2, 15
	srli	a9, a8, 6
	and	a9, a9, a11
	s8i	a9, a2, 87
	srli	a9, a8, 5
	and	a9, a9, a11
	s8i	a9, a2, 86
	srli	a9, a8, 3
	and	a9, a9, a11
	s8i	a9, a2, 85
	srli	a9, a8, 2
	and	a9, a9, a11
	s8i	a9, a2, 84
	srli	a9, a8, 1
	and	a9, a9, a11
	s8i	a9, a2, 83
	srli	a8, a8, 4
	and	a8, a8, a11
	s8i	a8, a2, 81
	retw.n
.LBB0_24:
	l32r	a10, .LCPI0_21
	l32r	a8, .LCPI0_22
	callx8	a8
.LBB0_25:
	l32r	a10, .LCPI0_19
	l32r	a8, .LCPI0_20
	callx8	a8
.LBB0_26:
	movi	a11, 128
	l32r	a12, .LCPI0_16
	l32r	a8, .LCPI0_17
	callx8	a8
.Lfunc_end0:
	.size	_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E4viewCsdoYA2e9vVBp_35wanted_animation_presentation_check, .Lfunc_end0-_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E4viewCsdoYA2e9vVBp_35wanted_animation_presentation_check

	.literal_position
	.literal .LCPI1_0, 33912
	.literal .LCPI1_1, 33926
	.literal .LCPI1_2, 24576
	.literal .LCPI1_3, 33922
	.literal .LCPI1_4, 65535
	.literal .LCPI1_5, .Lanon.f592282c2fe0f5a042c8743ac98eb923.13
	.literal .LCPI1_6, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text._RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E4viewCsdoYA2e9vVBp_35wanted_animation_presentation_check,"ax",@progbits
	.section	.text._RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore6retainCsdoYA2e9vVBp_35wanted_animation_presentation_check,"ax",@progbits
	.p2align	2
	.type	_RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore6retainCsdoYA2e9vVBp_35wanted_animation_presentation_check,@function
_RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore6retainCsdoYA2e9vVBp_35wanted_animation_presentation_check:
	entry	a1, 32
	mov.n	a8, a2
	movi.n	a10, 0
	l32r	a11, .LCPI1_0
	l32r	a12, .LCPI1_1
	movi.n	a2, 5
	j	.LBB1_2
.LBB1_1:
	addi	a10, a10, 32
	l32r	a9, .LCPI1_2
	beq	a10, a9, .LBB1_7
.LBB1_2:
	add.n	a9, a8, a10
	add.n	a13, a9, a12
	l8ui	a13, a13, 0
	beqi	a13, 2, .LBB1_1
	add.n	a13, a9, a11
	l32i.n	a13, a13, 0
	bne	a13, a3, .LBB1_1
	l32r	a8, .LCPI1_1
	add.n	a8, a9, a8
	l8ui	a8, a8, 0
	beqi	a8, 2, .LBB1_8
	l32r	a8, .LCPI1_3
	add.n	a8, a9, a8
	l16ui	a8, a8, 0
	l32r	a10, .LCPI1_4
	beq	a8, a10, .LBB1_9
	l32r	a10, .LCPI1_3
	add.n	a9, a9, a10
	addi.n	a8, a8, 1
	s16i	a8, a9, 0
	movi	a2, 255
.LBB1_7:
	retw.n
.LBB1_8:
	l32r	a10, .LCPI1_5
	l32r	a8, .LCPI1_6
	callx8	a8
.LBB1_9:
	movi.n	a2, 4
	retw.n
.Lfunc_end1:
	.size	_RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore6retainCsdoYA2e9vVBp_35wanted_animation_presentation_check, .Lfunc_end1-_RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore6retainCsdoYA2e9vVBp_35wanted_animation_presentation_check

	.literal_position
	.literal .LCPI2_0, 33912
	.literal .LCPI2_1, 33926
	.literal .LCPI2_2, 24576
	.literal .LCPI2_3, 33922
	.literal .LCPI2_4, .Lanon.f592282c2fe0f5a042c8743ac98eb923.16
	.literal .LCPI2_5, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text._RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore6retainCsdoYA2e9vVBp_35wanted_animation_presentation_check,"ax",@progbits
	.section	.text._RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore8unretainCsdoYA2e9vVBp_35wanted_animation_presentation_check,"ax",@progbits
	.p2align	2
	.type	_RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore8unretainCsdoYA2e9vVBp_35wanted_animation_presentation_check,@function
_RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore8unretainCsdoYA2e9vVBp_35wanted_animation_presentation_check:
	entry	a1, 32
	mov.n	a8, a2
	movi.n	a10, 0
	l32r	a11, .LCPI2_0
	l32r	a12, .LCPI2_1
	movi.n	a2, 5
	j	.LBB2_2
.LBB2_1:
	addi	a10, a10, 32
	l32r	a9, .LCPI2_2
	beq	a10, a9, .LBB2_7
.LBB2_2:
	add.n	a9, a8, a10
	add.n	a13, a9, a12
	l8ui	a13, a13, 0
	beqi	a13, 2, .LBB2_1
	add.n	a13, a9, a11
	l32i.n	a13, a13, 0
	bne	a13, a3, .LBB2_1
	l32r	a8, .LCPI2_1
	add.n	a8, a9, a8
	l8ui	a8, a8, 0
	beqi	a8, 2, .LBB2_8
	l32r	a8, .LCPI2_3
	add.n	a8, a9, a8
	l16ui	a8, a8, 0
	beqz	a8, .LBB2_7
	l32r	a10, .LCPI2_3
	add.n	a9, a9, a10
	addi.n	a8, a8, -1
	s16i	a8, a9, 0
	movi	a2, 255
.LBB2_7:
	retw.n
.LBB2_8:
	l32r	a10, .LCPI2_4
	l32r	a8, .LCPI2_5
	callx8	a8
.Lfunc_end2:
	.size	_RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore8unretainCsdoYA2e9vVBp_35wanted_animation_presentation_check, .Lfunc_end2-_RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore8unretainCsdoYA2e9vVBp_35wanted_animation_presentation_check

	.literal_position
	.literal .LCPI3_0, 11408
	.section	.text._RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore8unretainCsdoYA2e9vVBp_35wanted_animation_presentation_check,"ax",@progbits
	.section	.text.wanted_animation_presentations_bytes,"ax",@progbits
	.global	wanted_animation_presentations_bytes
	.p2align	2
	.type	wanted_animation_presentations_bytes,@function
wanted_animation_presentations_bytes:
	entry	a1, 32
	l32r	a2, .LCPI3_0
	retw.n
.Lfunc_end3:
	.size	wanted_animation_presentations_bytes, .Lfunc_end3-wanted_animation_presentations_bytes

	.section	.text.wanted_animation_presentations_event_bytes,"ax",@progbits
	.global	wanted_animation_presentations_event_bytes
	.p2align	2
	.type	wanted_animation_presentations_event_bytes,@function
wanted_animation_presentations_event_bytes:
	entry	a1, 32
	movi.n	a2, 24
	retw.n
.Lfunc_end4:
	.size	wanted_animation_presentations_event_bytes, .Lfunc_end4-wanted_animation_presentations_event_bytes

	.literal_position
	.literal .LCPI5_0, 10240
	.literal .LCPI5_1, 11324
	.literal .LCPI5_2, 11320
	.literal .LCPI5_3, 11252
	.literal .LCPI5_4, 11248
	.literal .LCPI5_5, 11180
	.literal .LCPI5_6, 11176
	.literal .LCPI5_7, 11108
	.literal .LCPI5_8, 11104
	.literal .LCPI5_9, 11036
	.literal .LCPI5_10, 11032
	.literal .LCPI5_11, 10964
	.literal .LCPI5_12, 10960
	.literal .LCPI5_13, 10892
	.literal .LCPI5_14, 10888
	.literal .LCPI5_15, 10820
	.literal .LCPI5_16, 10816
	.literal .LCPI5_17, 10748
	.literal .LCPI5_18, 10744
	.literal .LCPI5_19, 10676
	.literal .LCPI5_20, 10672
	.literal .LCPI5_21, 10604
	.literal .LCPI5_22, 10600
	.literal .LCPI5_23, 10532
	.literal .LCPI5_24, 10528
	.literal .LCPI5_25, 10460
	.literal .LCPI5_26, 10456
	.literal .LCPI5_27, 10388
	.literal .LCPI5_28, 10384
	.literal .LCPI5_29, 10316
	.literal .LCPI5_30, 10312
	.literal .LCPI5_31, 10244
	.literal .LCPI5_32, 11400
	.literal .LCPI5_33, 11396
	.literal .LCPI5_34, 11392
	.section	.text.wanted_animation_presentations_event_bytes,"ax",@progbits
	.section	.text.wanted_animation_presentations_init,"ax",@progbits
	.global	wanted_animation_presentations_init
	.p2align	2
	.type	wanted_animation_presentations_init,@function
wanted_animation_presentations_init:
	entry	a1, 32
	movi.n	a8, 0
	mov.n	a9, a8
.LBB5_1:
	add.n	a10, a2, a9
	s32i.n	a8, a10, 4
	s32i.n	a8, a10, 0
	addi	a9, a9, 40
	l32r	a10, .LCPI5_0
	bne	a9, a10, .LBB5_1
	l32r	a8, .LCPI5_1
	add.n	a9, a2, a8
	movi.n	a8, -1
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_2
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_3
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_4
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_5
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_6
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_7
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_8
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_9
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_10
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_11
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_12
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_13
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_14
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_15
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_16
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_17
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_18
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_19
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_20
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_21
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_22
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_23
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_24
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_25
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_26
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_27
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_28
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_29
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_30
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_31
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	addmi	a9, a2, 10240
	s32i.n	a8, a9, 0
	l32r	a8, .LCPI5_32
	add.n	a9, a2, a8
	movi.n	a8, 1
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_33
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI5_34
	add.n	a9, a2, a9
	movi.n	a10, 0
	s32i.n	a10, a9, 0
	mov.n	a2, a8
	retw.n
.Lfunc_end5:
	.size	wanted_animation_presentations_init, .Lfunc_end5-wanted_animation_presentations_init

	.literal_position
	.literal .LCPI6_0, 11392
	.literal .LCPI6_1, .Lanon.f592282c2fe0f5a042c8743ac98eb923.1
	.literal .LCPI6_2, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI6_3, 13832
	.literal .LCPI6_4, 19976
	.literal .LCPI6_5, 10240
	.literal .LCPI6_6, .Lanon.f592282c2fe0f5a042c8743ac98eb923.4
	.literal .LCPI6_7, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI6_8, .LJTI6_0
	.literal .LCPI6_9, 11400
	.literal .LCPI6_10, .Lanon.f592282c2fe0f5a042c8743ac98eb923.19
	.literal .LCPI6_11, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI6_12, 2048
	.literal .LCPI6_13, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI6_14, .LJTI6_1
	.literal .LCPI6_15, _RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore8unretainCsdoYA2e9vVBp_35wanted_animation_presentation_check
	.literal .LCPI6_16, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI6_17, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E4viewCsdoYA2e9vVBp_35wanted_animation_presentation_check
	.literal .LCPI6_18, 33912
	.literal .LCPI6_19, 33926
	.literal .LCPI6_20, 24576
	.literal .LCPI6_21, 33900
	.literal .LCPI6_22, 33896
	.literal .LCPI6_23, 13824
	.literal .LCPI6_24, memcmp
	.literal .LCPI6_25, 33924
	.literal .LCPI6_26, 33916
	.literal .LCPI6_27, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E4viewCsdoYA2e9vVBp_35wanted_animation_presentation_check
	.literal .LCPI6_28, 2146959360
	.literal .LCPI6_29, __unorddf2
	.literal .LCPI6_30, __unorddf2
	.literal .LCPI6_31, __gedf2
	.literal .LCPI6_32, __adddf3
	.literal .LCPI6_33, 2147483647
	.literal .LCPI6_34, 1048575
	.literal .LCPI6_35, 2146435072
	.literal .LCPI6_36, -1048576
	.literal .LCPI6_37, 2145386496
	.literal .LCPI6_38, 33920
	.literal .LCPI6_39, 65535
	.literal .LCPI6_40, .Lanon.f592282c2fe0f5a042c8743ac98eb923.9
	.literal .LCPI6_41, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI6_42, 6144
	.literal .LCPI6_43, __adddf3
	.literal .LCPI6_44, .Lanon.f592282c2fe0f5a042c8743ac98eb923.10
	.literal .LCPI6_45, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI6_46, .Lanon.f592282c2fe0f5a042c8743ac98eb923.8
	.literal .LCPI6_47, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI6_48, .Lanon.f592282c2fe0f5a042c8743ac98eb923.5
	.literal .LCPI6_49, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI6_50, .Lanon.f592282c2fe0f5a042c8743ac98eb923.11
	.literal .LCPI6_51, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI6_52, .Lanon.f592282c2fe0f5a042c8743ac98eb923.2
	.literal .LCPI6_53, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI6_54, -65536
	.literal .LCPI6_55, .Lanon.f592282c2fe0f5a042c8743ac98eb923.3
	.literal .LCPI6_56, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text.wanted_animation_presentations_init,"ax",@progbits
	.section	.text.wanted_animation_presentations_next,"ax",@progbits
	.global	wanted_animation_presentations_next
	.p2align	2
	.type	wanted_animation_presentations_next,@function
wanted_animation_presentations_next:
	entry	a1, 320
	l32r	a8, .LCPI6_0
	add.n	a8, a3, a8
	l32i.n	a10, a8, 0
	bnez	a10, .LBB6_1
	j	.LBB6_152
.LBB6_1:
	addi.n	a8, a10, -1
	movi.n	a15, 16
	bgeu	a15, a10, .LBB6_2
	j	.LBB6_163
.LBB6_2:
	movi.n	a13, 72
	mull	a9, a8, a13
	addmi	a14, a3, 10240
	add.n	a9, a14, a9
	l32i.n	a11, a9, 4
	l32i.n	a12, a9, 0
	and	a11, a12, a11
	bnei	a11, -1, .LBB6_3
	j	.LBB6_152
.LBB6_3:
	l32i.n	a9, a9, 56
	beq	a9, a4, .LBB6_4
	j	.LBB6_152
.LBB6_4:
	movi	a9, 255
	s32i.n	a9, a1, 56
	l32r	a9, .LCPI6_3
	add.n	a9, a5, a9
	s32i.n	a9, a1, 52
	l32r	a9, .LCPI6_4
	add.n	a9, a5, a9
	s32i.n	a9, a1, 60
	s32i	a13, a1, 132
	s32i	a14, a1, 128
.LBB6_5:
	mull	a8, a8, a13
	add.n	a6, a14, a8
	l32i.n	a9, a6, 4
	l32i.n	a11, a6, 0
	and	a8, a11, a9
	bnei	a8, -1, .LBB6_6
	j	.LBB6_153
.LBB6_6:
	s32i	a9, a1, 152
	s32i	a11, a1, 140
	s32i	a11, a1, 148
	l32i.n	a8, a6, 44
	s32i	a8, a1, 120
	l32i.n	a8, a6, 40
	s32i	a8, a1, 124
	l32i.n	a8, a6, 28
	s32i	a8, a1, 96
	l32i.n	a8, a6, 24
	s32i	a8, a1, 92
	l32i.n	a8, a6, 20
	s32i	a8, a1, 76
	l32i.n	a8, a6, 16
	s32i	a8, a1, 100
	l32i.n	a8, a6, 12
	s32i	a8, a1, 88
	l32i.n	a8, a6, 8
	s32i	a8, a1, 116
	addi	a11, a6, 66
	l8ui	a12, a6, 65
	l8ui	a8, a6, 64
	s32i	a8, a1, 144
	l32i.n	a7, a6, 60
	l32i.n	a14, a6, 56
	l16ui	a8, a6, 54
	s32i	a8, a1, 80
	l8ui	a8, a6, 53
	s32i	a8, a1, 112
	l8ui	a8, a6, 52
	s32i	a8, a1, 108
	l32i.n	a13, a6, 48
	addi	a9, a6, 34
	l16ui	a8, a6, 32
	s32i	a8, a1, 104
	l16ui	a8, a9, 4
	s16i	a8, a1, 172
	l16ui	a8, a9, 0
	s32i	a9, a1, 136
	l16ui	a9, a9, 2
	_slli	a9, a9, 16
	or	a8, a9, a8
	s32i	a8, a1, 168
	l16ui	a8, a11, 4
	s16i	a8, a1, 164
	l16ui	a8, a11, 0
	s32i	a11, a1, 84
	l16ui	a9, a11, 2
	_slli	a9, a9, 16
	or	a8, a9, a8
	s32i	a8, a1, 160
	movi.n	a9, 0
	j	.LBB6_8
.LBB6_7:
	addi	a9, a9, 40
	l32r	a8, .LCPI6_5
	bne	a9, a8, .LBB6_8
	j	.LBB6_152
.LBB6_8:
	add.n	a4, a3, a9
	l32i.n	a11, a4, 0
	movi.n	a8, 1
	and	a11, a11, a8
	beqz	a11, .LBB6_7
	l32i.n	a11, a4, 24
	bne	a11, a7, .LBB6_7
	s32i	a7, a1, 64
	s32i	a5, a1, 156
	mov.n	a7, a15
	s32i	a13, a1, 72
	l32i.n	a9, a4, 0
	and	a9, a9, a8
	l32i	a11, a1, 152
	bnez	a9, .LBB6_11
	j	.LBB6_159
.LBB6_11:
	movi.n	a13, 0
	mov.n	a9, a8
	l32i	a15, a1, 148
	bltu	a8, a15, .LBB6_12
	j	.LBB6_35
.LBB6_12:
	bne	a11, a13, .LBB6_13
	j	.LBB6_36
.LBB6_13:
	mov.n	a15, a7
	beq	a11, a13, .LBB6_14
	j	.LBB6_37
.LBB6_14:
	s32i	a14, a1, 68
	beq	a9, a13, .LBB6_16
.LBB6_15:
	l32i	a8, a1, 140
	addi.n	a13, a8, -1
.LBB6_16:
	l8ui	a8, a4, 32
	l16ui	a11, a4, 30
	l16ui	a9, a4, 28
	l32i.n	a5, a4, 24
	l32r	a14, .LCPI6_8
	addx4	a13, a13, a14
	l32i.n	a13, a13, 0
	jx	a13
.LBB6_17:
	l32i.n	a14, a4, 20
	l32i.n	a10, a4, 16
	s32i.n	a10, a1, 48
	l32i	a13, a1, 136
	l16ui	a10, a13, 4
	s16i	a10, a1, 180
	l16ui	a10, a13, 0
	l16ui	a13, a13, 2
	_slli	a13, a13, 16
	or	a10, a13, a10
	s32i	a10, a1, 176
	movi.n	a13, 6
	bgeu	a13, a12, .LBB6_18
	j	.LBB6_61
.LBB6_18:
	l32r	a10, .LCPI6_14
	addx4	a10, a12, a10
	l32i.n	a10, a10, 0
	jx	a10
.LBB6_19:
	s32i.n	a13, a1, 40
	s32i.n	a14, a1, 32
	movi.n	a11, 1
	l32i	a9, a1, 108
	and	a9, a9, a11
	l32i	a12, a1, 72
	bnez	a9, .LBB6_20
	j	.LBB6_152
.LBB6_20:
	movi	a9, 146
	mov.n	a5, a9
	bgeu	a9, a8, .LBB6_21
	j	.LBB6_152
.LBB6_21:
	_slli	a8, a8, 5
	l32i.n	a9, a1, 60
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a10, a8, 0
	and	a9, a10, a9
	bnei	a9, -1, .LBB6_22
	j	.LBB6_152
.LBB6_22:
	s32i.n	a7, a1, 36
	l32i	a9, a1, 112
	s32i	a11, a1, 108
	and	a9, a9, a11
	s8i	a9, a8, 17
	movi	a8, 184
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI6_17
	l32i	a11, a1, 156
	callx8	a8
	l32i	a8, a1, 188
	l32i	a9, a1, 184
	and	a8, a9, a8
	bnei	a8, -1, .LBB6_23
	j	.LBB6_152
.LBB6_23:
	movi	a8, 272
	add.n	a8, a1, a8
	l8ui	a7, a8, 0
	movi.n	a8, 0
	l32i	a11, a1, 72
	l32i	a15, a1, 108
	j	.LBB6_25
.LBB6_24:
	addi	a8, a8, 32
	l32r	a9, .LCPI6_20
	bne	a8, a9, .LBB6_25
	j	.LBB6_152
.LBB6_25:
	l32i	a9, a1, 156
	add.n	a9, a9, a8
	l32r	a10, .LCPI6_19
	add.n	a10, a9, a10
	l8ui	a10, a10, 0
	beqi	a10, 2, .LBB6_24
	l32r	a10, .LCPI6_18
	add.n	a10, a9, a10
	l32i.n	a10, a10, 0
	bne	a10, a11, .LBB6_24
	l32r	a8, .LCPI6_19
	add.n	a8, a9, a8
	l8ui	a8, a8, 0
	bnei	a8, 2, .LBB6_28
	j	.LBB6_160
.LBB6_28:
	l32r	a8, .LCPI6_21
	add.n	a8, a9, a8
	l32i.n	a8, a8, 0
	l32r	a10, .LCPI6_22
	add.n	a9, a9, a10
	l32i.n	a10, a9, 0
	movi.n	a11, 0
	j	.LBB6_30
.LBB6_29:
	add.n	a11, a11, a14
	l32r	a9, .LCPI6_23
	bne	a11, a9, .LBB6_30
	j	.LBB6_152
.LBB6_30:
	movi	a14, 216
	l32i	a9, a1, 156
	add.n	a9, a9, a11
	l32i.n	a12, a9, 0
	and	a12, a12, a15
	beqz	a12, .LBB6_29
	l32i.n	a12, a9, 12
	xor	a12, a12, a8
	l32i.n	a13, a9, 8
	xor	a13, a13, a10
	or	a12, a13, a12
	l32i	a13, a1, 72
	bnez	a12, .LBB6_29
	bgeu	a5, a7, .LBB6_33
	j	.LBB6_152
.LBB6_33:
	_slli	a8, a7, 5
	l32i.n	a10, a1, 60
	add.n	a8, a10, a8
	l32i.n	a10, a8, 4
	l32i.n	a11, a8, 0
	and	a10, a11, a10
	bnei	a10, -1, .LBB6_34
	j	.LBB6_152
.LBB6_34:
	s32i.n	a7, a1, 24
	s32i.n	a2, a1, 16
	addi	a10, a9, 16
	s32i.n	a10, a1, 44
	l32i.n	a8, a8, 24
	s32i.n	a8, a1, 20
	l32i	a8, a9, 208
	s32i.n	a8, a1, 28
	movi.n	a7, 0
	mov.n	a2, a14
	l32i	a14, a1, 68
	j	.LBB6_39
.LBB6_35:
	mov.n	a9, a13
	beq	a11, a13, .LBB6_36
	j	.LBB6_13
.LBB6_36:
	mov.n	a8, a13
	mov.n	a15, a7
	bne	a11, a13, .LBB6_37
	j	.LBB6_14
.LBB6_37:
	mov.n	a9, a8
	s32i	a14, a1, 68
	beq	a9, a13, .LBB6_171
	j	.LBB6_15
.LBB6_171:
	j	.LBB6_16
.LBB6_38:
	add.n	a7, a7, a2
	l32r	a8, .LCPI6_23
	bne	a7, a8, .LBB6_39
	j	.LBB6_97
.LBB6_39:
	l32i	a8, a1, 156
	add.n	a5, a8, a7
	l32i.n	a8, a5, 0
	and	a8, a8, a15
	beqz	a8, .LBB6_38
	addi	a10, a5, 16
	movi	a12, 192
	l32r	a8, .LCPI6_24
	l32i.n	a11, a1, 44
	callx8	a8
	l32i	a15, a1, 108
	l32i	a13, a1, 72
	l32i	a14, a1, 68
	bnez	a10, .LBB6_38
	l32i	a8, a5, 208
	l32i.n	a9, a1, 28
	bne	a8, a9, .LBB6_38
	l32i.n	a8, a5, 12
	l32i.n	a9, a5, 8
	movi.n	a10, 0
	j	.LBB6_71
.LBB6_43:
	mov.n	a7, a5
	beqz	a12, .LBB6_57
	l32i	a5, a1, 156
	beqi	a12, 1, .LBB6_45
	j	.LBB6_62
.LBB6_45:
	or	a8, a11, a15
	s16i	a8, a4, 30
	l32i	a8, a1, 152
	s32i.n	a8, a6, 4
	l32i	a8, a1, 148
	s32i.n	a8, a6, 0
	movi.n	a8, 2
	s8i	a8, a6, 65
	movi	a8, 192
	and	a8, a11, a8
	beqi	a8, 64, .LBB6_172
	j	.LBB6_63
.LBB6_172:
	j	.LBB6_146
.LBB6_46:
	mov.n	a7, a5
	l32i	a5, a1, 156
	bnez	a12, .LBB6_62
	l32i.n	a8, a4, 12
	s32i	a8, a1, 120
	l32i.n	a8, a4, 8
	s32i	a8, a1, 124
	l8ui	a8, a4, 33
	movi.n	a9, 1
	s8i	a9, a6, 65
	l32i	a9, a1, 116
	l32i.n	a12, a1, 56
	and	a12, a9, a12
	movi.n	a9, 0
	bne	a12, a9, .LBB6_48
	j	.LBB6_87
.LBB6_48:
	movi	a13, 512
	j	.LBB6_88
.LBB6_49:
	mov.n	a10, a5
	l32i	a5, a1, 156
	bnez	a12, .LBB6_62
	movi.n	a8, 64
	or	a8, a11, a8
	s16i	a8, a4, 30
	l32i	a8, a1, 152
	s32i.n	a8, a6, 4
	l32i	a8, a1, 148
	s32i.n	a8, a6, 0
	movi.n	a8, 1
	s8i	a8, a6, 65
	movi	a8, 144
	and	a8, a11, a8
	beqi	a8, 16, .LBB6_173
	j	.LBB6_63
.LBB6_173:
	j	.LBB6_145
.LBB6_51:
	l32i	a5, a1, 156
	bnez	a12, .LBB6_62
	movi.n	a8, 1
	or	a9, a11, a8
	s16i	a9, a4, 30
	l32i	a9, a1, 152
	s32i.n	a9, a6, 4
	l32i	a9, a1, 148
	s32i.n	a9, a6, 0
	s8i	a8, a6, 65
	movi.n	a8, 4
	and	a8, a11, a8
	l32i	a13, a1, 64
	beqz	a8, .LBB6_63
	l32r	a8, .LCPI6_0
	add.n	a8, a3, a8
	l32i.n	a10, a8, 0
	l32i	a9, a1, 132
	l32i	a11, a1, 128
	l32i	a12, a1, 68
	bnei	a10, 16, .LBB6_54
	j	.LBB6_152
.LBB6_54:
	l32r	a8, .LCPI6_9
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	bnei	a8, -1, .LBB6_55
	j	.LBB6_152
.LBB6_55:
	movi.n	a8, 15
	bgeu	a8, a10, .LBB6_56
	j	.LBB6_167
.LBB6_56:
	mull	a8, a10, a9
	add.n	a8, a11, a8
	movi.n	a9, 5
	s32i.n	a9, a8, 0
	movi.n	a9, 0
	s16i	a9, a8, 64
	s32i.n	a13, a8, 60
	s32i.n	a12, a8, 56
	j	.LBB6_95
.LBB6_57:
	movi.n	a10, 8
	and	a12, a11, a10
	l32i	a5, a1, 156
	bnez	a12, .LBB6_62
	or	a10, a11, a10
	s16i	a10, a4, 30
	l32i	a10, a1, 152
	s32i.n	a10, a6, 4
	l32i	a10, a1, 148
	s32i.n	a10, a6, 0
	movi.n	a10, 1
	s8i	a10, a6, 65
	movi	a12, 146
	bgeu	a12, a8, .LBB6_59
	j	.LBB6_152
.LBB6_59:
	_slli	a8, a8, 5
	l32i.n	a12, a1, 60
	add.n	a8, a12, a8
	l32i.n	a12, a8, 4
	l32i.n	a13, a8, 0
	and	a12, a13, a12
	bnei	a12, -1, .LBB6_60
	j	.LBB6_152
.LBB6_60:
	l8ui	a8, a8, 17
	and	a8, a8, a10
	bnez	a8, .LBB6_63
	j	.LBB6_154
.LBB6_61:
	l32i	a5, a1, 156
.LBB6_62:
	movi.n	a8, -1
	s32i.n	a8, a6, 0
	s32i.n	a8, a6, 4
	l32r	a8, .LCPI6_0
	add.n	a8, a3, a8
	l32i.n	a9, a8, 0
	addi.n	a9, a9, -1
	s32i.n	a9, a8, 0
	movi.n	a8, 1
	l32i	a9, a1, 144
	and	a8, a9, a8
	bnez	a8, .LBB6_143
.LBB6_63:
	l32r	a8, .LCPI6_0
	add.n	a8, a3, a8
	l32i.n	a10, a8, 0
	addi.n	a8, a10, -1
	l32i	a13, a1, 132
	l32i	a14, a1, 128
	bgeui	a8, 16, .LBB6_174
	j	.LBB6_5
.LBB6_174:
	j	.LBB6_164
.LBB6_64:
	movi.n	a8, 4
	or	a8, a11, a8
	s16i	a8, a4, 30
	l32i	a8, a1, 152
	s32i.n	a8, a6, 4
	l32i	a8, a1, 148
	s32i.n	a8, a6, 0
	s8i	a13, a6, 65
	movi.n	a8, 3
	and	a8, a11, a8
	beqz	a8, .LBB6_69
	l32r	a8, .LCPI6_0
	add.n	a8, a3, a8
	l32i.n	a10, a8, 0
	l32i	a9, a1, 132
	l32i	a11, a1, 128
	l32i	a12, a1, 68
	bnei	a10, 16, .LBB6_66
	j	.LBB6_152
.LBB6_66:
	l32r	a8, .LCPI6_9
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	bnei	a8, -1, .LBB6_67
	j	.LBB6_152
.LBB6_67:
	movi.n	a8, 15
	bgeu	a8, a10, .LBB6_68
	j	.LBB6_166
.LBB6_68:
	mull	a8, a10, a9
	add.n	a8, a11, a8
	movi.n	a9, 5
	s32i.n	a9, a8, 0
	movi.n	a9, 0
	s16i	a9, a8, 64
	l32i	a10, a1, 64
	s32i.n	a10, a8, 60
	s32i.n	a12, a8, 56
	s32i.n	a9, a8, 4
	l32r	a8, .LCPI6_0
	add.n	a8, a3, a8
	l32i.n	a9, a8, 0
	addi.n	a9, a9, 1
	s32i.n	a9, a8, 0
	mov.n	a15, a7
.LBB6_69:
	l32i	a5, a1, 156
	j	.LBB6_63
.LBB6_70:
	addi	a10, a10, 32
	l32r	a11, .LCPI6_20
	bne	a10, a11, .LBB6_71
	j	.LBB6_97
.LBB6_71:
	l32i	a11, a1, 156
	add.n	a11, a11, a10
	l32r	a12, .LCPI6_19
	add.n	a12, a11, a12
	l8ui	a12, a12, 0
	beqi	a12, 2, .LBB6_70
	l32r	a12, .LCPI6_25
	add.n	a12, a11, a12
	l8ui	a12, a12, 0
	l32i.n	a7, a1, 24
	bne	a12, a7, .LBB6_70
	l32r	a12, .LCPI6_26
	add.n	a12, a11, a12
	l32i.n	a12, a12, 0
	l32i.n	a7, a1, 20
	bne	a12, a7, .LBB6_70
	l32r	a12, .LCPI6_21
	add.n	a12, a11, a12
	l32i.n	a12, a12, 0
	xor	a12, a12, a8
	l32r	a13, .LCPI6_22
	add.n	a13, a11, a13
	l32i.n	a13, a13, 0
	xor	a13, a13, a9
	or	a12, a13, a12
	l32i	a13, a1, 72
	bnez	a12, .LBB6_70
	l32r	a8, .LCPI6_18
	add.n	a8, a11, a8
	l32i.n	a12, a8, 0
	movi	a8, 184
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI6_27
	l32i	a11, a1, 156
	s32i.n	a12, a1, 28
	callx8	a8
	l32i	a8, a1, 188
	l32i	a9, a1, 184
	and	a8, a9, a8
	bnei	a8, -1, .LBB6_76
	j	.LBB6_161
.LBB6_76:
	l32i	a8, a1, 236
	s32i.n	a8, a1, 44
	l32i	a8, a1, 232
	s32i	a8, a1, 124
	l32i	a8, a1, 228
	s32i.n	a8, a1, 12
	l32i	a8, a1, 224
	s32i.n	a8, a1, 20
	l32i	a8, a1, 216
	s32i.n	a8, a1, 8
	l32i	a2, a1, 92
	s32i.n	a2, a1, 40
	l32i	a5, a1, 96
	s32i	a5, a1, 120
	l32i	a4, a1, 108
	l32i	a8, a1, 100
	beqi	a8, 2, .LBB6_80
	l32i	a8, a1, 100
	beqi	a8, 1, .LBB6_78
	j	.LBB6_100
.LBB6_78:
	movi.n	a8, 1
	l32i	a9, a1, 140
	and	a8, a9, a8
	movi.n	a9, 0
	s32i.n	a9, a1, 24
	beqz	a8, .LBB6_104
	l32i	a8, a1, 116
	s32i.n	a8, a1, 40
	l32i	a8, a1, 88
	s32i	a8, a1, 120
	l32i	a4, a1, 140
	l32i.n	a5, a1, 24
	mov.n	a2, a5
.LBB6_80:
	l32r	a8, .LCPI6_29
	mov.n	a10, a2
	mov.n	a11, a5
	mov.n	a12, a2
	mov.n	a13, a11
	callx8	a8
	l32r	a8, .LCPI6_28
	s32i.n	a8, a1, 4
	movi.n	a7, 0
	bnez	a10, .LBB6_103
	l32r	a8, .LCPI6_30
	l32i.n	a10, a1, 40
	l32i	a11, a1, 120
	mov.n	a12, a10
	mov.n	a13, a11
	callx8	a8
	bnez	a10, .LBB6_103
	l32r	a8, .LCPI6_31
	l32i.n	a10, a1, 40
	l32i	a11, a1, 120
	mov.n	a12, a2
	mov.n	a13, a5
	callx8	a8
	movi.n	a8, -1
	bge	a8, a10, .LBB6_84
	l32i	a5, a1, 120
.LBB6_84:
	bge	a8, a10, .LBB6_86
	l32i.n	a2, a1, 40
.LBB6_86:
	l32i	a8, a1, 120
	s32i.n	a8, a1, 24
	s32i	a4, a1, 140
	j	.LBB6_108
.LBB6_87:
	movi	a13, 256
.LBB6_88:
	l32i	a6, a1, 64
	and	a14, a11, a13
	beqz	a14, .LBB6_63
	movi.n	a14, -1
	xor	a13, a13, a14
	and	a13, a11, a13
	s16i	a13, a4, 30
	beqz	a12, .LBB6_96
	movi.n	a8, 2
	or	a8, a13, a8
	s16i	a8, a4, 30
	movi.n	a8, 4
	and	a8, a11, a8
	beqz	a8, .LBB6_63
	l32i	a11, a1, 132
	l32i	a12, a1, 128
	l32i	a13, a1, 68
	bnei	a10, 16, .LBB6_92
	j	.LBB6_152
.LBB6_92:
	l32r	a8, .LCPI6_9
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	bnei	a8, -1, .LBB6_93
	j	.LBB6_152
.LBB6_93:
	movi.n	a8, 15
	bgeu	a8, a10, .LBB6_94
	j	.LBB6_169
.LBB6_94:
	mull	a8, a10, a11
	add.n	a8, a12, a8
	movi.n	a10, 5
	s32i.n	a10, a8, 0
	s16i	a9, a8, 64
	s32i.n	a6, a8, 60
	s32i.n	a13, a8, 56
.LBB6_95:
	s32i.n	a9, a8, 4
	l32r	a8, .LCPI6_0
	add.n	a8, a3, a8
	l32i.n	a9, a8, 0
	addi.n	a9, a9, 1
	s32i.n	a9, a8, 0
	j	.LBB6_63
.LBB6_96:
	l32r	a9, .LCPI6_12
	and	a9, a11, a9
	beqz	a9, .LBB6_63
	j	.LBB6_157
.LBB6_97:
	l32i.n	a8, a4, 0
	and	a8, a8, a15
	beqz	a8, .LBB6_162
	l16ui	a8, a4, 30
	movi.n	a9, 24
	or	a8, a8, a9
	s16i	a8, a4, 30
	l32i.n	a2, a1, 16
	l32i	a8, a1, 152
	l32i	a12, a1, 64
	l32i	a10, a1, 124
	l32i	a11, a1, 120
.LBB6_99:
	l32i	a9, a1, 92
	s32i.n	a9, a6, 24
	l32i	a9, a1, 100
	s32i.n	a9, a6, 16
	l32i	a9, a1, 116
	s32i.n	a9, a6, 8
	l32i	a9, a1, 148
	s32i.n	a9, a6, 0
	l32i	a9, a1, 104
	s16i	a9, a6, 32
	l32i	a9, a1, 96
	s32i.n	a9, a6, 28
	l32i	a9, a1, 76
	s32i.n	a9, a6, 20
	l32i	a9, a1, 88
	s32i.n	a9, a6, 12
	s32i.n	a8, a6, 4
	l16ui	a8, a1, 172
	l32i	a9, a1, 136
	s16i	a8, a9, 4
	l16ui	a8, a1, 170
	s16i	a8, a9, 2
	l16ui	a8, a1, 168
	s16i	a8, a9, 0
	s32i.n	a11, a6, 44
	s32i.n	a10, a6, 40
	l32i.n	a8, a1, 40
	s8i	a8, a6, 65
	l32i	a8, a1, 144
	s8i	a8, a6, 64
	s32i.n	a12, a6, 60
	s32i.n	a14, a6, 56
	l32i	a8, a1, 80
	s16i	a8, a6, 54
	l32i	a8, a1, 112
	s8i	a8, a6, 53
	s8i	a15, a6, 52
	s32i.n	a13, a6, 48
	l16ui	a8, a1, 164
	l32i	a9, a1, 84
	s16i	a8, a9, 4
	l16ui	a8, a1, 162
	s16i	a8, a9, 2
	l16ui	a8, a1, 160
	s16i	a8, a9, 0
	l32i.n	a15, a1, 36
	j	.LBB6_69
.LBB6_100:
	movi.n	a8, 1
	l32i	a9, a1, 140
	and	a8, a9, a8
	l32r	a5, .LCPI6_28
	movi.n	a2, 0
	l32i	a9, a1, 88
	s32i	a9, a1, 120
	beq	a8, a2, .LBB6_105
	l32i	a9, a1, 88
	s32i.n	a9, a1, 24
	beq	a8, a2, .LBB6_106
.LBB6_102:
	l32i	a9, a1, 116
	s32i.n	a9, a1, 40
	beq	a8, a2, .LBB6_107
	j	.LBB6_108
.LBB6_103:
	l32i	a8, a1, 120
	s32i.n	a8, a1, 24
	s32i	a4, a1, 140
	mov.n	a2, a7
	l32i.n	a5, a1, 4
	j	.LBB6_108
.LBB6_104:
	l32r	a5, .LCPI6_28
	l32i.n	a2, a1, 24
	s32i.n	a2, a1, 40
	s32i	a5, a1, 120
	j	.LBB6_108
.LBB6_105:
	s32i	a5, a1, 120
	l32i	a9, a1, 88
	s32i.n	a9, a1, 24
	bne	a8, a2, .LBB6_102
.LBB6_106:
	s32i.n	a2, a1, 24
	l32i	a9, a1, 116
	s32i.n	a9, a1, 40
	bne	a8, a2, .LBB6_108
.LBB6_107:
	s32i.n	a2, a1, 40
.LBB6_108:
	l32r	a8, .LCPI6_32
	l32i.n	a10, a1, 48
	l32i.n	a11, a1, 32
	mov.n	a12, a2
	mov.n	a13, a5
	callx8	a8
	s32i.n	a10, a1, 4
	movi.n	a8, 1
	movi.n	a9, 0
	mov.n	a10, a8
	l32i	a12, a1, 124
	beq	a12, a9, .LBB6_110
	mov.n	a10, a9
.LBB6_110:
	l32r	a12, .LCPI6_33
	l32i.n	a13, a1, 44
	and	a12, a13, a12
	sub	a15, a12, a10
	l32r	a7, .LCPI6_34
	mov.n	a13, a8
	bltu	a15, a7, .LBB6_111
	j	.LBB6_134
.LBB6_111:
	mov.n	a14, a8
	l32i	a10, a1, 124
	bne	a10, a9, .LBB6_112
	j	.LBB6_135
.LBB6_112:
	mov.n	a10, a14
	beq	a15, a7, .LBB6_113
	j	.LBB6_136
.LBB6_113:
	mov.n	a15, a8
	l32i.n	a13, a1, 44
	blt	a13, a9, .LBB6_115
.LBB6_114:
	mov.n	a15, a9
.LBB6_115:
	l32r	a4, .LCPI6_35
	xor	a13, a12, a4
	l32i	a7, a1, 124
	or	a13, a7, a13
	mov.n	a7, a8
	beq	a13, a9, .LBB6_116
	j	.LBB6_137
.LBB6_116:
	mov.n	a13, a8
	blt	a4, a12, .LBB6_117
	j	.LBB6_138
.LBB6_117:
	beq	a12, a4, .LBB6_118
	j	.LBB6_139
.LBB6_118:
	l32r	a13, .LCPI6_36
	add.n	a12, a12, a13
	l32r	a13, .LCPI6_37
	bltu	a12, a13, .LBB6_120
.LBB6_119:
	mov.n	a8, a9
.LBB6_120:
	and	a9, a10, a15
	or	a9, a9, a7
	or	a9, a9, a14
	and	a8, a8, a15
	or	a8, a9, a8
	l32i.n	a2, a1, 16
	l32i	a12, a1, 156
	l32i.n	a13, a1, 28
	bnez	a8, .LBB6_152
	movi.n	a8, 0
	j	.LBB6_123
.LBB6_122:
	addi	a8, a8, 32
	l32r	a9, .LCPI6_20
	bne	a8, a9, .LBB6_123
	j	.LBB6_152
.LBB6_123:
	add.n	a9, a12, a8
	l32r	a10, .LCPI6_19
	add.n	a10, a9, a10
	l8ui	a10, a10, 0
	beqi	a10, 2, .LBB6_122
	l32r	a10, .LCPI6_18
	add.n	a10, a9, a10
	l32i.n	a10, a10, 0
	bne	a10, a13, .LBB6_122
	l32r	a8, .LCPI6_19
	add.n	a8, a9, a8
	l8ui	a8, a8, 0
	bnei	a8, 2, .LBB6_126
	j	.LBB6_165
.LBB6_126:
	l32r	a8, .LCPI6_38
	add.n	a8, a9, a8
	l16ui	a8, a8, 0
	l32r	a10, .LCPI6_39
	bne	a8, a10, .LBB6_127
	j	.LBB6_140
.LBB6_127:
	movi	a10, 127
	bgeu	a10, a8, .LBB6_128
	j	.LBB6_170
.LBB6_128:
	movi.n	a10, 48
	mull	a10, a8, a10
	l32i.n	a12, a1, 52
	add.n	a12, a12, a10
	l32i	a10, a1, 140
	l32i.n	a14, a1, 8
	addx4	a10, a14, a10
	addi.n	a10, a10, 2
	s8i	a10, a12, 44
	l32i.n	a10, a1, 28
	s32i.n	a10, a12, 40
	l32i.n	a10, a1, 44
	s32i.n	a10, a12, 36
	l32i	a10, a1, 124
	s32i.n	a10, a12, 32
	movi.n	a13, 1
	and	a15, a14, a13
	movi.n	a14, 0
	bne	a15, a14, .LBB6_130
	s32i.n	a14, a1, 12
.LBB6_130:
	l32i.n	a10, a1, 12
	s32i.n	a10, a12, 28
	bne	a15, a14, .LBB6_132
	s32i.n	a14, a1, 20
.LBB6_132:
	l32i.n	a10, a1, 20
	s32i.n	a10, a12, 24
	s32i.n	a11, a12, 20
	l32i.n	a10, a1, 4
	s32i.n	a10, a12, 16
	l32i.n	a10, a1, 24
	s32i.n	a10, a12, 12
	l32i.n	a10, a1, 40
	s32i.n	a10, a12, 8
	s32i.n	a14, a12, 4
	s32i.n	a13, a12, 0
	l32r	a10, .LCPI6_19
	add.n	a10, a9, a10
	l8ui	a10, a10, 0
	bnei	a10, 2, .LBB6_133
	j	.LBB6_168
.LBB6_133:
	l32r	a10, .LCPI6_38
	add.n	a9, a9, a10
	s16i	a8, a9, 0
	l16ui	a8, a1, 180
	s16i	a8, a1, 172
	l32i	a8, a1, 176
	s32i	a8, a1, 168
	l32r	a8, .LCPI6_43
	l32i.n	a10, a1, 48
	l32i.n	a11, a1, 32
	l32i.n	a12, a1, 40
	l32i	a13, a1, 120
	callx8	a8
	movi.n	a8, 3
	s32i.n	a8, a1, 40
	l32i.n	a2, a1, 16
	l32i	a14, a1, 68
	l32i	a8, a1, 152
	l32i	a13, a1, 72
	l32i	a15, a1, 108
	l32i	a12, a1, 64
	j	.LBB6_99
.LBB6_134:
	mov.n	a13, a9
	mov.n	a14, a8
	l32i	a10, a1, 124
	beq	a10, a9, .LBB6_135
	j	.LBB6_112
.LBB6_135:
	mov.n	a14, a9
	mov.n	a10, a14
	bne	a15, a7, .LBB6_136
	j	.LBB6_113
.LBB6_136:
	mov.n	a10, a13
	mov.n	a15, a8
	l32i.n	a13, a1, 44
	blt	a13, a9, .LBB6_175
	j	.LBB6_114
.LBB6_175:
	j	.LBB6_115
.LBB6_137:
	mov.n	a7, a9
	mov.n	a13, a8
	bge	a4, a12, .LBB6_138
	j	.LBB6_117
.LBB6_138:
	mov.n	a13, a9
	bne	a12, a4, .LBB6_139
	j	.LBB6_118
.LBB6_139:
	mov.n	a14, a13
	l32r	a13, .LCPI6_36
	add.n	a12, a12, a13
	l32r	a13, .LCPI6_37
	bltu	a12, a13, .LBB6_176
	j	.LBB6_119
.LBB6_176:
	j	.LBB6_120
.LBB6_140:
	movi.n	a12, 0
	mov.n	a8, a12
	l32i.n	a2, a1, 16
.LBB6_141:
	l32i.n	a10, a1, 52
	add.n	a10, a10, a12
	l32i.n	a13, a10, 4
	l32i.n	a10, a10, 0
	or	a10, a10, a13
	beqz	a10, .LBB6_128
	addi	a12, a12, 48
	addi.n	a8, a8, 1
	l32r	a10, .LCPI6_42
	bne	a12, a10, .LBB6_141
	j	.LBB6_152
.LBB6_143:
	movi.n	a10, 0
	l32i.n	a12, a1, 56
.LBB6_144:
	s32i.n	a14, a2, 20
	s32i.n	a11, a2, 16
	s32i.n	a15, a2, 12
	s32i.n	a13, a2, 8
	s16i	a9, a2, 2
	s8i	a8, a2, 1
	s8i	a12, a2, 0
	l32r	a8, .LCPI6_39
	and	a8, a5, a8
	l32r	a9, .LCPI6_54
	and	a9, a10, a9
	or	a8, a9, a8
	s32i.n	a8, a2, 4
	retw.n
.LBB6_145:
	movi	a8, 192
	or	a8, a11, a8
	s16i	a8, a4, 30
	movi.n	a12, 6
	mov.n	a5, a10
	j	.LBB6_144
.LBB6_146:
	movi	a8, 144
	or	a8, a11, a8
	s16i	a8, a4, 30
	movi.n	a12, 6
	j	.LBB6_155
.LBB6_147:
	movi.n	a8, 2
	s8i	a8, a6, 65
	movi.n	a15, 0
	movi.n	a12, 1
	mov.n	a13, a5
	l32i	a5, a1, 104
	mov.n	a10, a15
	l32i.n	a11, a1, 48
	j	.LBB6_144
.LBB6_148:
	movi.n	a8, 1
	s8i	a8, a6, 65
	srli	a10, a11, 10
	and	a8, a10, a8
	movi.n	a12, 0
	mov.n	a10, a5
	j	.LBB6_144
.LBB6_149:
	movi	a9, 256
	or	a9, a11, a9
	s16i	a9, a4, 30
	l32i	a9, a1, 152
	s32i.n	a9, a6, 4
	l32i	a9, a1, 148
	s32i.n	a9, a6, 0
	movi.n	a9, 4
	s8i	a9, a6, 65
	movi.n	a10, 0
	movi.n	a12, 2
	l32i.n	a13, a1, 48
	mov.n	a15, a14
	mov.n	a11, a5
	mov.n	a14, a10
	j	.LBB6_144
.LBB6_150:
	movi	a9, 512
	or	a9, a11, a9
	s16i	a9, a4, 30
	l32i	a9, a1, 152
	s32i.n	a9, a6, 4
	l32i	a9, a1, 148
	s32i.n	a9, a6, 0
	movi.n	a9, 5
	s8i	a9, a6, 65
	movi.n	a14, 1
	movi.n	a12, 2
	movi.n	a10, 0
	mov.n	a11, a5
	j	.LBB6_158
.LBB6_151:
	movi.n	a8, 32
	or	a8, a11, a8
	s16i	a8, a4, 30
	l32r	a8, .LCPI6_15
	l32i	a10, a1, 156
	l32i	a7, a1, 72
	mov.n	a11, a7
	callx8	a8
	movi	a8, 255
	and	a9, a10, a8
	l32i	a10, a1, 68
	beq	a9, a8, .LBB6_156
.LBB6_152:
	movi	a8, 255
	s8i	a8, a2, 0
	retw.n
.LBB6_153:
	l32r	a10, .LCPI6_55
	l32r	a8, .LCPI6_56
	callx8	a8
.LBB6_154:
	srli	a8, a11, 10
	and	a8, a8, a10
	movi.n	a12, 4
.LBB6_155:
	mov.n	a5, a7
	mov.n	a10, a5
	j	.LBB6_144
.LBB6_156:
	l32i	a8, a1, 92
	s32i.n	a8, a6, 24
	l32i	a8, a1, 100
	s32i.n	a8, a6, 16
	l32i	a8, a1, 116
	s32i.n	a8, a6, 8
	l32i	a8, a1, 148
	s32i.n	a8, a6, 0
	l32i	a8, a1, 104
	s16i	a8, a6, 32
	l32i	a8, a1, 96
	s32i.n	a8, a6, 28
	l32i	a8, a1, 76
	s32i.n	a8, a6, 20
	l32i	a8, a1, 88
	s32i.n	a8, a6, 12
	l32i	a8, a1, 152
	s32i.n	a8, a6, 4
	l16ui	a8, a1, 172
	l32i	a9, a1, 136
	s16i	a8, a9, 4
	l16ui	a8, a1, 170
	s16i	a8, a9, 2
	l16ui	a8, a1, 168
	s16i	a8, a9, 0
	l32i	a8, a1, 120
	s32i.n	a8, a6, 44
	l32i	a8, a1, 124
	s32i.n	a8, a6, 40
	movi.n	a8, 7
	s8i	a8, a6, 65
	l32i	a8, a1, 144
	s8i	a8, a6, 64
	l32i	a8, a1, 64
	s32i.n	a8, a6, 60
	s32i.n	a10, a6, 56
	l32i	a8, a1, 80
	s16i	a8, a6, 54
	l32i	a8, a1, 112
	s8i	a8, a6, 53
	l32i	a8, a1, 108
	s8i	a8, a6, 52
	s32i.n	a7, a6, 48
	l16ui	a8, a1, 164
	l32i	a9, a1, 84
	s16i	a8, a9, 4
	l16ui	a8, a1, 162
	s16i	a8, a9, 2
	l16ui	a8, a1, 160
	s16i	a8, a9, 0
	movi.n	a12, 5
	mov.n	a10, a5
	j	.LBB6_144
.LBB6_157:
	movi.n	a12, 3
	mov.n	a5, a7
	mov.n	a10, a5
.LBB6_158:
	l32i	a13, a1, 124
	l32i	a15, a1, 120
	j	.LBB6_144
.LBB6_159:
	l32r	a10, .LCPI6_6
	l32r	a8, .LCPI6_7
	callx8	a8
.LBB6_160:
	l32r	a10, .LCPI6_50
	l32r	a8, .LCPI6_51
	callx8	a8
.LBB6_161:
	l32i.n	a2, a1, 16
	movi	a8, 255
	s8i	a8, a2, 0
	retw.n
.LBB6_162:
	l32r	a10, .LCPI6_48
	l32r	a8, .LCPI6_49
	callx8	a8
.LBB6_163:
	movi.n	a11, 16
	l32r	a12, .LCPI6_1
	l32r	a9, .LCPI6_2
	mov.n	a10, a8
	callx8	a9
.LBB6_164:
	movi.n	a11, 16
	l32r	a12, .LCPI6_52
	l32r	a9, .LCPI6_53
	mov.n	a10, a8
	callx8	a9
.LBB6_165:
	l32r	a10, .LCPI6_46
	l32r	a8, .LCPI6_47
	callx8	a8
.LBB6_166:
	movi.n	a11, 16
	l32r	a12, .LCPI6_10
	l32r	a8, .LCPI6_16
	callx8	a8
.LBB6_167:
	movi.n	a11, 16
	l32r	a12, .LCPI6_10
	l32r	a8, .LCPI6_13
	callx8	a8
.LBB6_168:
	l32r	a10, .LCPI6_44
	l32r	a8, .LCPI6_45
	callx8	a8
.LBB6_169:
	movi.n	a11, 16
	l32r	a12, .LCPI6_10
	l32r	a8, .LCPI6_11
	callx8	a8
.LBB6_170:
	movi	a11, 128
	l32r	a12, .LCPI6_40
	l32r	a9, .LCPI6_41
	mov.n	a10, a8
	callx8	a9
.Lfunc_end6:
	.size	wanted_animation_presentations_next, .Lfunc_end6-wanted_animation_presentations_next
	.section	.rodata.wanted_animation_presentations_next,"a",@progbits
	.p2align	2, 0x0
.LJTI6_0:
	.word	.LBB6_17
	.word	.LBB6_51
	.word	.LBB6_46
	.word	.LBB6_49
	.word	.LBB6_43
.LJTI6_1:
	.word	.LBB6_148
	.word	.LBB6_147
	.word	.LBB6_19
	.word	.LBB6_149
	.word	.LBB6_150
	.word	.LBB6_64
	.word	.LBB6_151

	.literal_position
	.literal .LCPI7_0, 10240
	.literal .LCPI7_1, 11400
	.literal .LCPI7_2, 11392
	.literal .LCPI7_3, .Lanon.f592282c2fe0f5a042c8743ac98eb923.6
	.literal .LCPI7_4, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI7_5, 10304
	.literal .LCPI7_6, 10300
	.literal .LCPI7_7, 10296
	.literal .LCPI7_8, 10244
	.section	.rodata.wanted_animation_presentations_next,"a",@progbits
	.section	.text.wanted_animation_presentations_observe,"ax",@progbits
	.global	wanted_animation_presentations_observe
	.p2align	2
	.type	wanted_animation_presentations_observe,@function
wanted_animation_presentations_observe:
	entry	a1, 32
	movi.n	a9, 0
	movi.n	a11, 1
	mov.n	a8, a9
	j	.LBB7_2
.LBB7_1:
	addi	a8, a8, 40
	l32r	a10, .LCPI7_0
	beq	a8, a10, .LBB7_9
.LBB7_2:
	add.n	a10, a2, a8
	l32i.n	a12, a10, 0
	and	a12, a12, a11
	beqz	a12, .LBB7_1
	l32i.n	a10, a10, 24
	bne	a10, a3, .LBB7_1
	l32r	a8, .LCPI7_2
	add.n	a8, a2, a8
	l32i.n	a10, a8, 0
	beqi	a10, 16, .LBB7_9
	l32r	a8, .LCPI7_1
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	beqi	a8, -1, .LBB7_8
	l32r	a9, .LCPI7_1
	add.n	a9, a2, a9
	addi.n	a12, a8, 1
	s32i.n	a12, a9, 0
	bgeui	a10, 16, .LBB7_10
	movi.n	a9, 72
	mull	a9, a10, a9
	add.n	a9, a2, a9
	addmi	a10, a9, 10240
	movi.n	a12, 4
	s32i.n	a12, a10, 0
	l32r	a10, .LCPI7_5
	add.n	a10, a9, a10
	s16i	a11, a10, 0
	l32r	a10, .LCPI7_6
	add.n	a10, a9, a10
	s32i.n	a3, a10, 0
	l32r	a10, .LCPI7_7
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI7_8
	add.n	a9, a9, a10
	movi.n	a10, 0
	s32i.n	a10, a9, 0
	l32r	a9, .LCPI7_2
	add.n	a9, a2, a9
	l32i.n	a10, a9, 0
	addi.n	a10, a10, 1
	s32i.n	a10, a9, 0
	mov.n	a9, a11
.LBB7_8:
	mov.n	a2, a9
	mov.n	a3, a8
	retw.n
.LBB7_9:
	mov.n	a2, a9
	mov.n	a3, a8
	retw.n
.LBB7_10:
	movi.n	a11, 16
	l32r	a12, .LCPI7_3
	l32r	a8, .LCPI7_4
	callx8	a8
.Lfunc_end7:
	.size	wanted_animation_presentations_observe, .Lfunc_end7-wanted_animation_presentations_observe

	.literal_position
	.literal .LCPI8_0, 10240
	.literal .LCPI8_1, .Lanon.f592282c2fe0f5a042c8743ac98eb923.20
	.literal .LCPI8_2, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI8_3, 11392
	.literal .LCPI8_4, .Lanon.f592282c2fe0f5a042c8743ac98eb923.21
	.literal .LCPI8_5, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.literal .LCPI8_6, 10300
	.section	.text.wanted_animation_presentations_observe,"ax",@progbits
	.section	.text.wanted_animation_presentations_release,"ax",@progbits
	.global	wanted_animation_presentations_release
	.p2align	2
	.type	wanted_animation_presentations_release,@function
wanted_animation_presentations_release:
	entry	a1, 32
	mov.n	a8, a2
	movi.n	a9, 0
	movi.n	a2, 1
	mov.n	a11, a9
	j	.LBB8_2
.LBB8_1:
	addi	a11, a11, 40
	l32r	a10, .LCPI8_0
	beq	a11, a10, .LBB8_12
.LBB8_2:
	add.n	a10, a8, a11
	l32i.n	a12, a10, 0
	and	a12, a12, a2
	beqz	a12, .LBB8_1
	l32i.n	a12, a10, 24
	bne	a12, a3, .LBB8_1
	l32i.n	a11, a10, 0
	and	a11, a11, a2
	beqz	a11, .LBB8_14
	l16ui	a11, a10, 30
	movi	a12, 816
	and	a11, a11, a12
	movi.n	a12, 48
	bne	a11, a12, .LBB8_12
	l32r	a11, .LCPI8_3
	add.n	a11, a8, a11
	l32i.n	a11, a11, 0
	movi.n	a12, 17
	bgeu	a11, a12, .LBB8_15
	beqz	a11, .LBB8_13
	movi.n	a12, 72
	mull	a11, a11, a12
	l32r	a12, .LCPI8_6
	add.n	a8, a8, a12
	j	.LBB8_10
.LBB8_9:
	addi	a11, a11, -72
	addi	a8, a8, 72
	beqz	a11, .LBB8_13
.LBB8_10:
	addi	a12, a8, -56
	l32i.n	a12, a12, 0
	addi	a13, a8, -60
	l32i.n	a13, a13, 0
	and	a12, a13, a12
	beqi	a12, -1, .LBB8_9
	l32i.n	a12, a8, 0
	bne	a12, a3, .LBB8_9
.LBB8_12:
	mov.n	a2, a9
	retw.n
.LBB8_13:
	movi.n	a8, 0
	s32i.n	a8, a10, 4
	s32i.n	a8, a10, 0
	retw.n
.LBB8_14:
	l32r	a10, .LCPI8_1
	l32r	a8, .LCPI8_2
	callx8	a8
.LBB8_15:
	movi.n	a10, 0
	movi.n	a12, 16
	l32r	a13, .LCPI8_4
	l32r	a8, .LCPI8_5
	callx8	a8
.Lfunc_end8:
	.size	wanted_animation_presentations_release, .Lfunc_end8-wanted_animation_presentations_release

	.literal_position
	.literal .LCPI9_0, 11392
	.literal .LCPI9_1, .Lanon.f592282c2fe0f5a042c8743ac98eb923.1
	.literal .LCPI9_2, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI9_3, 10244
	.section	.text.wanted_animation_presentations_release,"ax",@progbits
	.section	.text.wanted_animation_presentations_result,"ax",@progbits
	.global	wanted_animation_presentations_result
	.p2align	2
	.type	wanted_animation_presentations_result,@function
wanted_animation_presentations_result:
	entry	a1, 32
	mov.n	a8, a2
	l32r	a9, .LCPI9_0
	add.n	a9, a8, a9
	l32i.n	a9, a9, 0
	movi.n	a2, 0
	beqz	a9, .LBB9_10
	addi.n	a10, a9, -1
	movi.n	a11, 16
	bltu	a11, a9, .LBB9_14
	movi.n	a9, 72
	mull	a9, a10, a9
	add.n	a8, a8, a9
	l32r	a9, .LCPI9_3
	add.n	a9, a8, a9
	l32i.n	a10, a9, 0
	addmi	a8, a8, 10240
	l32i.n	a9, a8, 0
	and	a11, a9, a10
	beqi	a11, -1, .LBB9_10
	l32i.n	a11, a8, 56
	bne	a11, a3, .LBB9_10
	movi.n	a11, 2
	bltu	a9, a11, .LBB9_6
	mov.n	a11, a2
	bne	a10, a2, .LBB9_7
	j	.LBB9_8
.LBB9_6:
	movi.n	a11, 1
	beq	a10, a2, .LBB9_8
.LBB9_7:
	mov.n	a11, a2
.LBB9_8:
	bnez	a11, .LBB9_11
	beqi	a9, 1, .LBB9_11
.LBB9_10:
	retw.n
.LBB9_11:
	l8ui	a9, a8, 65
	bnei	a9, 2, .LBB9_10
	l8ui	a9, a8, 52
	bnez	a9, .LBB9_10
	l32i.n	a9, a1, 32
	s32i.n	a6, a8, 8
	s32i.n	a4, a8, 0
	s8i	a9, a8, 53
	movi.n	a2, 1
	s8i	a2, a8, 52
	s32i.n	a7, a8, 12
	s32i.n	a5, a8, 4
	retw.n
.LBB9_14:
	l32r	a12, .LCPI9_1
	l32r	a8, .LCPI9_2
	callx8	a8
.Lfunc_end9:
	.size	wanted_animation_presentations_result, .Lfunc_end9-wanted_animation_presentations_result

	.literal_position
	.literal .LCPI10_0, 2147483647
	.literal .LCPI10_1, 1048575
	.literal .LCPI10_2, 2146435072
	.literal .LCPI10_3, -1048576
	.literal .LCPI10_4, 2145386496
	.literal .LCPI10_5, 11400
	.literal .LCPI10_6, 11392
	.literal .LCPI10_7, 11396
	.literal .LCPI10_8, 10240
	.literal .LCPI10_9, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E4viewCsdoYA2e9vVBp_35wanted_animation_presentation_check
	.literal .LCPI10_10, 19980
	.literal .LCPI10_11, 19976
	.literal .LCPI10_12, __eqdf2
	.literal .LCPI10_13, _RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore6retainCsdoYA2e9vVBp_35wanted_animation_presentation_check
	.literal .LCPI10_14, 2048
	.literal .LCPI10_15, .Lanon.f592282c2fe0f5a042c8743ac98eb923.6
	.literal .LCPI10_16, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI10_17, 2146959360
	.section	.text.wanted_animation_presentations_result,"ax",@progbits
	.section	.text.wanted_animation_presentations_start,"ax",@progbits
	.global	wanted_animation_presentations_start
	.p2align	2
	.type	wanted_animation_presentations_start,@function
wanted_animation_presentations_start:
	entry	a1, 208
	movi	a10, 255
	and	a8, a7, a10
	movi.n	a9, 24
	bgeu	a9, a8, .LBB10_2
	movi.n	a4, 0
	s32i.n	a4, a2, 0
	retw.n
.LBB10_2:
	s32i.n	a4, a1, 60
	s32i.n	a10, a1, 52
	s32i.n	a5, a1, 56
	l32i	a4, a1, 212
	l32i	a5, a1, 208
	movi.n	a9, 1
	movi.n	a8, 0
	mov.n	a11, a9
	beq	a5, a8, .LBB10_4
	mov.n	a11, a8
.LBB10_4:
	l32r	a10, .LCPI10_0
	and	a10, a4, a10
	sub	a12, a10, a11
	l32r	a14, .LCPI10_1
	mov.n	a15, a9
	bltu	a12, a14, .LBB10_8
	mov.n	a15, a8
	s32i	a2, a1, 68
	mov.n	a11, a9
	beq	a5, a8, .LBB10_9
.LBB10_6:
	mov.n	a13, a11
	beq	a12, a14, .LBB10_10
.LBB10_7:
	mov.n	a13, a15
	s32i.n	a6, a1, 48
	mov.n	a12, a9
	bge	a4, a8, .LBB10_11
	j	.LBB10_12
.LBB10_8:
	s32i	a2, a1, 68
	mov.n	a11, a9
	bne	a5, a8, .LBB10_6
.LBB10_9:
	mov.n	a11, a8
	mov.n	a13, a11
	bne	a12, a14, .LBB10_7
.LBB10_10:
	s32i.n	a6, a1, 48
	mov.n	a12, a9
	blt	a4, a8, .LBB10_12
.LBB10_11:
	mov.n	a12, a8
.LBB10_12:
	l32r	a14, .LCPI10_2
	xor	a15, a10, a14
	or	a6, a5, a15
	mov.n	a15, a9
	beq	a6, a8, .LBB10_20
	mov.n	a15, a8
	and	a6, a13, a12
	mov.n	a13, a9
	bge	a14, a10, .LBB10_21
.LBB10_14:
	or	a15, a6, a15
	beq	a10, a14, .LBB10_16
.LBB10_15:
	mov.n	a11, a13
.LBB10_16:
	or	a11, a15, a11
	l32r	a13, .LCPI10_3
	add.n	a10, a10, a13
	l32r	a13, .LCPI10_4
	bltu	a10, a13, .LBB10_18
	mov.n	a9, a8
.LBB10_18:
	and	a9, a9, a12
	or	a9, a11, a9
	beqz	a9, .LBB10_22
	mov.n	a4, a8
	l32i	a2, a1, 68
	s32i.n	a4, a2, 0
	retw.n
.LBB10_20:
	and	a6, a13, a12
	mov.n	a13, a9
	blt	a14, a10, .LBB10_14
.LBB10_21:
	mov.n	a13, a8
	or	a15, a6, a15
	bne	a10, a14, .LBB10_15
	j	.LBB10_16
.LBB10_22:
	s32i.n	a4, a1, 36
	l32i	a11, a1, 216
	l32i.n	a9, a11, 0
	movi.n	a10, 2
	xor	a9, a9, a10
	l32i.n	a10, a11, 4
	or	a10, a9, a10
	l32i.n	a6, a11, 12
	s32i.n	a11, a1, 40
	l32i.n	a9, a11, 8
	s32i	a9, a1, 64
	l32i	a2, a1, 68
	s32i.n	a10, a1, 44
	bnez	a10, .LBB10_40
	movi.n	a9, 1
	movi.n	a4, 0
	mov.n	a11, a9
	l32i	a10, a1, 64
	beq	a10, a4, .LBB10_25
	mov.n	a11, a4
.LBB10_25:
	l32r	a10, .LCPI10_0
	and	a10, a6, a10
	sub	a12, a10, a11
	l32r	a14, .LCPI10_1
	mov.n	a15, a9
	bltu	a12, a14, .LBB10_29
	mov.n	a15, a4
	mov.n	a11, a9
	l32i	a13, a1, 64
	beq	a13, a4, .LBB10_30
.LBB10_27:
	mov.n	a13, a11
	beq	a12, a14, .LBB10_31
.LBB10_28:
	mov.n	a13, a15
	mov.n	a12, a9
	mov.n	a2, a6
	bge	a6, a4, .LBB10_32
	j	.LBB10_33
.LBB10_29:
	mov.n	a11, a9
	l32i	a13, a1, 64
	bne	a13, a4, .LBB10_27
.LBB10_30:
	mov.n	a11, a4
	mov.n	a13, a11
	bne	a12, a14, .LBB10_28
.LBB10_31:
	mov.n	a12, a9
	mov.n	a2, a6
	blt	a6, a4, .LBB10_33
.LBB10_32:
	mov.n	a12, a4
.LBB10_33:
	l32r	a14, .LCPI10_2
	xor	a15, a10, a14
	l32i	a6, a1, 64
	or	a6, a6, a15
	mov.n	a15, a9
	beq	a6, a4, .LBB10_46
	mov.n	a15, a4
	and	a6, a13, a12
	mov.n	a13, a9
	bge	a14, a10, .LBB10_47
.LBB10_35:
	or	a15, a6, a15
	beq	a10, a14, .LBB10_37
.LBB10_36:
	mov.n	a11, a13
.LBB10_37:
	or	a11, a15, a11
	l32r	a13, .LCPI10_3
	add.n	a10, a10, a13
	l32r	a13, .LCPI10_4
	mov.n	a6, a2
	bltu	a10, a13, .LBB10_39
	mov.n	a9, a4
.LBB10_39:
	and	a9, a9, a12
	or	a9, a11, a9
	l32i	a2, a1, 68
	bnez	a9, .LBB10_56
.LBB10_40:
	l32r	a9, .LCPI10_6
	mov.n	a10, a3
	add.n	a9, a10, a9
	l32i.n	a14, a9, 0
	beqi	a14, 16, .LBB10_48
	l32r	a9, .LCPI10_5
	add.n	a9, a10, a9
	l32i.n	a12, a9, 0
	beqi	a12, -1, .LBB10_48
	l32r	a9, .LCPI10_7
	add.n	a9, a10, a9
	l32i.n	a13, a9, 0
	mov.n	a4, a8
	bnei	a13, -1, .LBB10_43
	j	.LBB10_56
.LBB10_43:
	s32i.n	a6, a1, 32
	l32i	a8, a1, 220
	s32i.n	a8, a1, 28
	mov.n	a11, a3
	addmi	a15, a11, 10240
	movi.n	a4, 0
	mov.n	a8, a4
.LBB10_44:
	add.n	a6, a11, a8
	l32i.n	a9, a6, 4
	l32i.n	a10, a6, 0
	or	a9, a10, a9
	beqz	a9, .LBB10_49
	addi	a8, a8, 40
	l32r	a9, .LCPI10_8
	bne	a8, a9, .LBB10_44
	j	.LBB10_56
.LBB10_46:
	and	a6, a13, a12
	mov.n	a13, a9
	blt	a14, a10, .LBB10_35
.LBB10_47:
	mov.n	a13, a4
	or	a15, a6, a15
	bne	a10, a14, .LBB10_36
	j	.LBB10_37
.LBB10_48:
	mov.n	a4, a8
	s32i.n	a4, a2, 0
	retw.n
.LBB10_49:
	s32i.n	a15, a1, 12
	s32i.n	a14, a1, 16
	s32i.n	a13, a1, 20
	s32i.n	a12, a1, 24
	addi	a10, a1, 72
	l32r	a8, .LCPI10_9
	l32i.n	a11, a1, 60
	l32i.n	a12, a1, 56
	callx8	a8
	l32i	a8, a1, 76
	l32i	a9, a1, 72
	and	a8, a9, a8
	bnei	a8, -1, .LBB10_50
	j	.LBB10_58
.LBB10_50:
	l8ui	a13, a1, 160
	movi	a8, 146
	l32i	a2, a1, 68
	bltu	a8, a13, .LBB10_56
	_slli	a8, a13, 5
	l32i.n	a11, a1, 60
	add.n	a8, a11, a8
	l32r	a9, .LCPI10_10
	add.n	a9, a8, a9
	l32i.n	a10, a9, 0
	l32r	a9, .LCPI10_11
	add.n	a8, a8, a9
	l32i.n	a9, a8, 0
	and	a10, a9, a10
	beqi	a10, -1, .LBB10_56
	l32i	a12, a1, 140
	l32i	a14, a1, 136
	l32i.n	a10, a1, 44
	bnez	a10, .LBB10_57
	movi.n	a10, 1
	and	a9, a9, a10
	beqz	a9, .LBB10_56
	s32i.n	a14, a1, 4
	s32i.n	a13, a1, 8
	s32i.n	a12, a1, 44
	l32i.n	a13, a8, 12
	l32i.n	a12, a8, 8
	l32r	a8, .LCPI10_12
	l32i	a10, a1, 64
	l32i.n	a11, a1, 32
	callx8	a8
	l32i.n	a11, a1, 60
	bnez	a10, .LBB10_58
.LBB10_55:
	l32r	a8, .LCPI10_13
	mov.n	a10, a11
	l32i.n	a11, a1, 56
	callx8	a8
	l32i.n	a9, a1, 52
	and	a8, a10, a9
	l32i	a2, a1, 68
	l32i.n	a13, a1, 24
	l32i.n	a14, a1, 20
	l32i.n	a10, a1, 16
	beq	a8, a9, .LBB10_59
.LBB10_56:
	s32i.n	a4, a2, 0
	retw.n
.LBB10_57:
	s32i.n	a14, a1, 4
	s32i.n	a13, a1, 8
	s32i.n	a12, a1, 44
	movi.n	a8, 1
	and	a8, a9, a8
	beqz	a8, .LBB10_55
.LBB10_58:
	l32i	a2, a1, 68
	s32i.n	a4, a2, 0
	retw.n
.LBB10_59:
	l32r	a8, .LCPI10_7
	add.n	a8, a3, a8
	addi.n	a9, a14, 1
	s32i.n	a9, a8, 0
	l32i.n	a8, a1, 40
	l8ui	a8, a8, 18
	s32i.n	a5, a6, 16
	l32i.n	a9, a1, 4
	s32i.n	a9, a6, 8
	movi.n	a4, 1
	s32i.n	a4, a6, 0
	s8i	a7, a6, 33
	l32i.n	a9, a1, 8
	s8i	a9, a6, 32
	l32i.n	a9, a1, 48
	s16i	a9, a6, 28
	s32i.n	a14, a6, 24
	movi.n	a9, 0
	l32i.n	a11, a1, 28
	bne	a11, a9, .LBB10_61
	mov.n	a11, a9
	j	.LBB10_62
.LBB10_61:
	l32r	a11, .LCPI10_14
.LBB10_62:
	l32i.n	a12, a1, 12
	_slli	a8, a8, 10
	or	a8, a8, a11
	s16i	a8, a6, 30
	l32i.n	a8, a1, 36
	s32i.n	a8, a6, 20
	l32i.n	a8, a1, 44
	s32i.n	a8, a6, 12
	s32i.n	a9, a6, 4
	l32r	a8, .LCPI10_5
	add.n	a8, a3, a8
	addi.n	a9, a13, 1
	s32i.n	a9, a8, 0
	bgeui	a10, 16, .LBB10_64
	movi.n	a8, 72
	mull	a8, a10, a8
	add.n	a8, a12, a8
	movi.n	a9, 0
	s32i.n	a9, a8, 0
	s32i.n	a9, a8, 4
	l32i.n	a12, a1, 40
	l32i.n	a10, a12, 0
	s32i.n	a10, a8, 16
	l32i.n	a10, a12, 8
	s32i.n	a10, a8, 24
	l32i.n	a10, a12, 16
	s32i.n	a10, a8, 32
	l32i.n	a10, a12, 20
	l32i.n	a11, a12, 12
	l32i.n	a12, a12, 4
	s32i.n	a9, a8, 40
	s16i	a4, a8, 64
	s32i.n	a14, a8, 60
	s32i.n	a13, a8, 56
	s16i	a9, a8, 52
	l32i.n	a9, a1, 56
	s32i.n	a9, a8, 48
	s32i.n	a12, a8, 20
	s32i.n	a11, a8, 28
	s32i.n	a10, a8, 36
	l32r	a9, .LCPI10_17
	s32i.n	a9, a8, 44
	l32r	a8, .LCPI10_6
	add.n	a8, a3, a8
	l32i.n	a9, a8, 0
	addi.n	a9, a9, 1
	s32i.n	a9, a8, 0
	s32i.n	a13, a2, 8
	s32i.n	a14, a2, 4
	s32i.n	a4, a2, 0
	retw.n
.LBB10_64:
	movi.n	a11, 16
	l32r	a12, .LCPI10_15
	l32r	a8, .LCPI10_16
	callx8	a8
.Lfunc_end10:
	.size	wanted_animation_presentations_start, .Lfunc_end10-wanted_animation_presentations_start

	.literal_position
	.literal .LCPI11_0, 10240
	.literal .LCPI11_1, 11400
	.literal .LCPI11_2, 11392
	.literal .LCPI11_3, .Lanon.f592282c2fe0f5a042c8743ac98eb923.6
	.literal .LCPI11_4, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI11_5, 10304
	.literal .LCPI11_6, 10300
	.literal .LCPI11_7, 10296
	.literal .LCPI11_8, 10244
	.section	.text.wanted_animation_presentations_start,"ax",@progbits
	.section	.text.wanted_animation_presentations_symbol,"ax",@progbits
	.global	wanted_animation_presentations_symbol
	.p2align	2
	.type	wanted_animation_presentations_symbol,@function
wanted_animation_presentations_symbol:
	entry	a1, 32
	movi.n	a9, 0
	movi.n	a11, 1
	mov.n	a8, a9
	j	.LBB11_2
.LBB11_1:
	addi	a8, a8, 40
	l32r	a10, .LCPI11_0
	beq	a8, a10, .LBB11_9
.LBB11_2:
	add.n	a10, a2, a8
	l32i.n	a12, a10, 0
	and	a12, a12, a11
	beqz	a12, .LBB11_1
	l32i.n	a10, a10, 24
	bne	a10, a3, .LBB11_1
	l32r	a8, .LCPI11_2
	add.n	a8, a2, a8
	l32i.n	a10, a8, 0
	beqi	a10, 16, .LBB11_9
	l32r	a8, .LCPI11_1
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	beqi	a8, -1, .LBB11_8
	l32r	a9, .LCPI11_1
	add.n	a9, a2, a9
	addi.n	a12, a8, 1
	s32i.n	a12, a9, 0
	movi.n	a9, 15
	bltu	a9, a10, .LBB11_10
	movi.n	a9, 72
	mull	a9, a10, a9
	add.n	a9, a2, a9
	addmi	a10, a9, 10240
	movi.n	a12, 2
	s32i.n	a12, a10, 0
	l32r	a10, .LCPI11_5
	add.n	a10, a9, a10
	s16i	a11, a10, 0
	l32r	a10, .LCPI11_6
	add.n	a10, a9, a10
	s32i.n	a3, a10, 0
	l32r	a10, .LCPI11_7
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI11_8
	add.n	a9, a9, a10
	movi.n	a10, 0
	s32i.n	a10, a9, 0
	l32r	a9, .LCPI11_2
	add.n	a9, a2, a9
	l32i.n	a10, a9, 0
	addi.n	a10, a10, 1
	s32i.n	a10, a9, 0
	mov.n	a9, a11
.LBB11_8:
	mov.n	a2, a9
	mov.n	a3, a8
	retw.n
.LBB11_9:
	mov.n	a2, a9
	mov.n	a3, a8
	retw.n
.LBB11_10:
	movi.n	a11, 16
	l32r	a12, .LCPI11_3
	l32r	a8, .LCPI11_4
	callx8	a8
.Lfunc_end11:
	.size	wanted_animation_presentations_symbol, .Lfunc_end11-wanted_animation_presentations_symbol

	.literal_position
	.literal .LCPI12_0, 10240
	.literal .LCPI12_1, 11400
	.literal .LCPI12_2, 11392
	.literal .LCPI12_3, .Lanon.f592282c2fe0f5a042c8743ac98eb923.6
	.literal .LCPI12_4, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI12_5, 10304
	.literal .LCPI12_6, 10300
	.literal .LCPI12_7, 10296
	.literal .LCPI12_8, 10248
	.literal .LCPI12_9, 10244
	.section	.text.wanted_animation_presentations_symbol,"ax",@progbits
	.section	.text.wanted_animation_presentations_timer,"ax",@progbits
	.global	wanted_animation_presentations_timer
	.p2align	2
	.type	wanted_animation_presentations_timer,@function
wanted_animation_presentations_timer:
	entry	a1, 32
	movi.n	a9, 0
	movi.n	a11, 1
	mov.n	a8, a9
	j	.LBB12_2
.LBB12_1:
	addi	a8, a8, 40
	l32r	a10, .LCPI12_0
	beq	a8, a10, .LBB12_9
.LBB12_2:
	add.n	a10, a2, a8
	l32i.n	a12, a10, 0
	and	a12, a12, a11
	beqz	a12, .LBB12_1
	l32i.n	a10, a10, 24
	bne	a10, a3, .LBB12_1
	l32r	a8, .LCPI12_2
	add.n	a8, a2, a8
	l32i.n	a10, a8, 0
	beqi	a10, 16, .LBB12_9
	l32r	a8, .LCPI12_1
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	beqi	a8, -1, .LBB12_8
	l32r	a9, .LCPI12_1
	add.n	a9, a2, a9
	addi.n	a12, a8, 1
	s32i.n	a12, a9, 0
	movi.n	a9, 15
	bltu	a9, a10, .LBB12_10
	movi.n	a9, 72
	mull	a9, a10, a9
	add.n	a9, a2, a9
	addmi	a10, a9, 10240
	movi.n	a12, 3
	s32i.n	a12, a10, 0
	l32r	a10, .LCPI12_5
	add.n	a10, a9, a10
	s16i	a11, a10, 0
	l32r	a10, .LCPI12_6
	add.n	a10, a9, a10
	s32i.n	a3, a10, 0
	l32r	a10, .LCPI12_7
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI12_8
	add.n	a10, a9, a10
	s8i	a4, a10, 0
	l32r	a10, .LCPI12_9
	add.n	a9, a9, a10
	movi.n	a10, 0
	s32i.n	a10, a9, 0
	l32r	a9, .LCPI12_2
	add.n	a9, a2, a9
	l32i.n	a10, a9, 0
	addi.n	a10, a10, 1
	s32i.n	a10, a9, 0
	mov.n	a9, a11
.LBB12_8:
	mov.n	a2, a9
	mov.n	a3, a8
	retw.n
.LBB12_9:
	mov.n	a2, a9
	mov.n	a3, a8
	retw.n
.LBB12_10:
	movi.n	a11, 16
	l32r	a12, .LCPI12_3
	l32r	a8, .LCPI12_4
	callx8	a8
.Lfunc_end12:
	.size	wanted_animation_presentations_timer, .Lfunc_end12-wanted_animation_presentations_timer

	.literal_position
	.literal .LCPI13_0, 58488
	.section	.text.wanted_animation_presentations_timer,"ax",@progbits
	.section	.text.wanted_current_instances_bytes,"ax",@progbits
	.global	wanted_current_instances_bytes
	.p2align	2
	.type	wanted_current_instances_bytes,@function
wanted_current_instances_bytes:
	entry	a1, 32
	l32r	a2, .LCPI13_0
	retw.n
.Lfunc_end13:
	.size	wanted_current_instances_bytes, .Lfunc_end13-wanted_current_instances_bytes

	.literal_position
	.literal .LCPI14_0, 360224
	.section	.text.wanted_current_instances_bytes,"ax",@progbits
	.section	.text.wanted_current_lines_bytes,"ax",@progbits
	.global	wanted_current_lines_bytes
	.p2align	2
	.type	wanted_current_lines_bytes,@function
wanted_current_lines_bytes:
	entry	a1, 32
	l32r	a2, .LCPI14_0
	retw.n
.Lfunc_end14:
	.size	wanted_current_lines_bytes, .Lfunc_end14-wanted_current_lines_bytes

	.literal_position
	.literal .LCPI15_0, 65936
	.section	.text.wanted_current_lines_bytes,"ax",@progbits
	.section	.text.wanted_current_symbols_bytes,"ax",@progbits
	.global	wanted_current_symbols_bytes
	.p2align	2
	.type	wanted_current_symbols_bytes,@function
wanted_current_symbols_bytes:
	entry	a1, 32
	l32r	a2, .LCPI15_0
	retw.n
.Lfunc_end15:
	.size	wanted_current_symbols_bytes, .Lfunc_end15-wanted_current_symbols_bytes

	.literal_position
	.literal .LCPI16_0, 298784
	.section	.text.wanted_current_symbols_bytes,"ax",@progbits
	.section	.text.wanted_current_texts_bytes,"ax",@progbits
	.global	wanted_current_texts_bytes
	.p2align	2
	.type	wanted_current_texts_bytes,@function
wanted_current_texts_bytes:
	entry	a1, 32
	l32r	a2, .LCPI16_0
	retw.n
.Lfunc_end16:
	.size	wanted_current_texts_bytes, .Lfunc_end16-wanted_current_texts_bytes

	.literal_position
	.literal .LCPI17_0, 12880
	.section	.text.wanted_current_texts_bytes,"ax",@progbits
	.section	.text.wanted_current_timers_bytes,"ax",@progbits
	.global	wanted_current_timers_bytes
	.p2align	2
	.type	wanted_current_timers_bytes,@function
wanted_current_timers_bytes:
	entry	a1, 32
	l32r	a2, .LCPI17_0
	retw.n
.Lfunc_end17:
	.size	wanted_current_timers_bytes, .Lfunc_end17-wanted_current_timers_bytes

	.literal_position
	.literal .LCPI18_0, _RNvMs1_NtCsjJ35ykBksse_12wanted_round16symbol_animationNtB5_4Bank14requested_loop
	.section	.text.wanted_current_timers_bytes,"ax",@progbits
	.section	.text.wanted_requested_loop,"ax",@progbits
	.global	wanted_requested_loop
	.p2align	2
	.type	wanted_requested_loop,@function
wanted_requested_loop:
	entry	a1, 32
	mov.n	a12, a4
	mov.n	a11, a3
	mov.n	a10, a2
	l32r	a8, .LCPI18_0
	callx8	a8
	movi.n	a8, 1
	and	a9, a10, a8
	movi.n	a10, 0
	bne	a9, a10, .LBB18_2
	and	a2, a11, a8
	retw.n
.LBB18_2:
	movi.n	a2, 2
	retw.n
.Lfunc_end18:
	.size	wanted_requested_loop, .Lfunc_end18-wanted_requested_loop

	.literal_position
	.literal .LCPI19_0, 16842751
	.literal .LCPI19_1, 12586
	.literal .LCPI19_2, 65535
	.literal .LCPI19_3, .Lanon.f592282c2fe0f5a042c8743ac98eb923.18
	.literal .LCPI19_4, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI19_5, 12292
	.literal .LCPI19_6, 12288
	.section	.text.wanted_requested_loop,"ax",@progbits
	.section	.text.wanted_schedule_source_timer,"ax",@progbits
	.global	wanted_schedule_source_timer
	.p2align	2
	.type	wanted_schedule_source_timer,@function
wanted_schedule_source_timer:
	entry	a1, 32
	movi	a8, 255
	and	a10, a3, a8
	movi	a8, 146
	bgeu	a8, a10, .LBB19_2
	movi.n	a8, 0
	mov.n	a2, a8
	retw.n
.LBB19_2:
	movi.n	a8, 0
	mov.n	a9, a8
	mov.n	a12, a8
.LBB19_3:
	add.n	a11, a2, a12
	l8ui	a13, a11, 19
	bnei	a13, 1, .LBB19_6
	addi.n	a9, a9, 1
	addi	a12, a12, 24
	l32r	a11, .LCPI19_6
	bne	a12, a11, .LBB19_3
.LBB19_5:
	mov.n	a2, a8
	retw.n
.LBB19_6:
	l32i.n	a12, a11, 12
	beqi	a12, -1, .LBB19_5
	s32i.n	a5, a11, 4
	s32i.n	a4, a11, 0
	s32i.n	a6, a11, 8
	addi.n	a8, a12, 1
	s32i.n	a8, a11, 12
	l32r	a8, .LCPI19_0
	s32i.n	a8, a11, 16
	addx2	a11, a10, a2
	l32r	a8, .LCPI19_1
	add.n	a8, a11, a8
	l16ui	a10, a8, 0
	l32r	a12, .LCPI19_2
	beq	a10, a12, .LBB19_10
	movi	a11, 512
	bgeu	a10, a11, .LBB19_12
	movi.n	a11, 24
	mull	a10, a10, a11
	add.n	a10, a2, a10
	s16i	a9, a10, 16
	j	.LBB19_11
.LBB19_10:
	l32r	a10, .LCPI19_5
	add.n	a10, a11, a10
	s16i	a9, a10, 0
.LBB19_11:
	s16i	a9, a8, 0
	addmi	a8, a2, 12288
	l32i.n	a9, a8, 0
	addi.n	a9, a9, 1
	s32i.n	a9, a8, 0
	movi.n	a8, 1
	mov.n	a2, a8
	retw.n
.LBB19_12:
	l32r	a12, .LCPI19_3
	l32r	a8, .LCPI19_4
	callx8	a8
.Lfunc_end19:
	.size	wanted_schedule_source_timer, .Lfunc_end19-wanted_schedule_source_timer

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.0,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.f592282c2fe0f5a042c8743ac98eb923.0:
	.asciz	"/Users/xyz/Documents/Codex/2026-11-26/i-want-to-make-a-simulator/outputs/wanted-round/src/animation_presentation.rs"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.0, 116

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.1,@object
	.section	.rodata..Lanon.f592282c2fe0f5a042c8743ac98eb923.1,"a",@progbits
	.p2align	2, 0x0
.Lanon.f592282c2fe0f5a042c8743ac98eb923.1:
	.word	.Lanon.f592282c2fe0f5a042c8743ac98eb923.0
	.asciz	"s\000\000\000K\001\000\000\033\000\000"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.1, 16

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.2,@object
	.section	.rodata..Lanon.f592282c2fe0f5a042c8743ac98eb923.2,"a",@progbits
	.p2align	2, 0x0
.Lanon.f592282c2fe0f5a042c8743ac98eb923.2:
	.word	.Lanon.f592282c2fe0f5a042c8743ac98eb923.0
	.asciz	"s\000\000\000\220\001\000\000\031\000\000"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.2, 16

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.3,@object
	.section	.rodata..Lanon.f592282c2fe0f5a042c8743ac98eb923.3,"a",@progbits
	.p2align	2, 0x0
.Lanon.f592282c2fe0f5a042c8743ac98eb923.3:
	.word	.Lanon.f592282c2fe0f5a042c8743ac98eb923.0
	.asciz	"s\000\000\000\220\001\000\000(\000\000"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.3, 16

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.4,@object
	.section	.rodata..Lanon.f592282c2fe0f5a042c8743ac98eb923.4,"a",@progbits
	.p2align	2, 0x0
.Lanon.f592282c2fe0f5a042c8743ac98eb923.4:
	.word	.Lanon.f592282c2fe0f5a042c8743ac98eb923.0
	.asciz	"s\000\000\000\222\001\000\000%\000\000"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.4, 16

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.5,@object
	.section	.rodata..Lanon.f592282c2fe0f5a042c8743ac98eb923.5,"a",@progbits
	.p2align	2, 0x0
.Lanon.f592282c2fe0f5a042c8743ac98eb923.5:
	.word	.Lanon.f592282c2fe0f5a042c8743ac98eb923.0
	.asciz	"s\000\000\000\304\001\000\0006\000\000"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.5, 16

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.6,@object
	.section	.rodata..Lanon.f592282c2fe0f5a042c8743ac98eb923.6,"a",@progbits
	.p2align	2, 0x0
.Lanon.f592282c2fe0f5a042c8743ac98eb923.6:
	.word	.Lanon.f592282c2fe0f5a042c8743ac98eb923.0
	.asciz	"s\000\000\000\003\001\000\000\t\000\000"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.6, 16

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.7,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.f592282c2fe0f5a042c8743ac98eb923.7:
	.asciz	"/Users/xyz/Documents/Codex/2026-11-26/i-want-to-make-a-simulator/outputs/wanted-round/src/presentation_instances.rs"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.7, 116

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.8,@object
	.section	.rodata..Lanon.f592282c2fe0f5a042c8743ac98eb923.8,"a",@progbits
	.p2align	2, 0x0
.Lanon.f592282c2fe0f5a042c8743ac98eb923.8:
	.word	.Lanon.f592282c2fe0f5a042c8743ac98eb923.7
	.asciz	"s\000\000\000+\001\000\000!\000\000"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.8, 16

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.9,@object
	.section	.rodata..Lanon.f592282c2fe0f5a042c8743ac98eb923.9,"a",@progbits
	.p2align	2, 0x0
.Lanon.f592282c2fe0f5a042c8743ac98eb923.9:
	.word	.Lanon.f592282c2fe0f5a042c8743ac98eb923.7
	.asciz	"s\000\000\000<\001\000\000\t\000\000"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.9, 16

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.10,@object
	.section	.rodata..Lanon.f592282c2fe0f5a042c8743ac98eb923.10,"a",@progbits
	.p2align	2, 0x0
.Lanon.f592282c2fe0f5a042c8743ac98eb923.10:
	.word	.Lanon.f592282c2fe0f5a042c8743ac98eb923.7
	.asciz	"s\000\000\000F\001\000\000\"\000\000"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.10, 16

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.11,@object
	.section	.rodata..Lanon.f592282c2fe0f5a042c8743ac98eb923.11,"a",@progbits
	.p2align	2, 0x0
.Lanon.f592282c2fe0f5a042c8743ac98eb923.11:
	.word	.Lanon.f592282c2fe0f5a042c8743ac98eb923.7
	.asciz	"s\000\000\000\027\001\000\0006\000\000"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.11, 16

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.12,@object
	.section	.rodata..Lanon.f592282c2fe0f5a042c8743ac98eb923.12,"a",@progbits
	.p2align	2, 0x0
.Lanon.f592282c2fe0f5a042c8743ac98eb923.12:
	.word	.Lanon.f592282c2fe0f5a042c8743ac98eb923.7
	.asciz	"s\000\000\000J\001\000\000-\000\000"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.12, 16

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.13,@object
	.section	.rodata..Lanon.f592282c2fe0f5a042c8743ac98eb923.13,"a",@progbits
	.p2align	2, 0x0
.Lanon.f592282c2fe0f5a042c8743ac98eb923.13:
	.word	.Lanon.f592282c2fe0f5a042c8743ac98eb923.7
	.asciz	"s\000\000\000\177\001\000\000*\000\000"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.13, 16

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.14,@object
	.section	.rodata..Lanon.f592282c2fe0f5a042c8743ac98eb923.14,"a",@progbits
	.p2align	2, 0x0
.Lanon.f592282c2fe0f5a042c8743ac98eb923.14:
	.word	.Lanon.f592282c2fe0f5a042c8743ac98eb923.7
	.asciz	"s\000\000\000\032\001\000\000-\000\000"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.14, 16

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.15,@object
	.section	.rodata..Lanon.f592282c2fe0f5a042c8743ac98eb923.15,"a",@progbits
	.p2align	2, 0x0
.Lanon.f592282c2fe0f5a042c8743ac98eb923.15:
	.word	.Lanon.f592282c2fe0f5a042c8743ac98eb923.7
	.asciz	"s\000\000\000\036\001\000\000\021\000\000"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.15, 16

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.16,@object
	.section	.rodata..Lanon.f592282c2fe0f5a042c8743ac98eb923.16,"a",@progbits
	.p2align	2, 0x0
.Lanon.f592282c2fe0f5a042c8743ac98eb923.16:
	.word	.Lanon.f592282c2fe0f5a042c8743ac98eb923.7
	.asciz	"s\000\000\000\205\001\000\000*\000\000"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.16, 16

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.17,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.f592282c2fe0f5a042c8743ac98eb923.17:
	.asciz	"/Users/xyz/Documents/Codex/2026-11-26/i-want-to-make-a-simulator/outputs/wanted-round/src/presentation_timers.rs"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.17, 113

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.18,@object
	.section	.rodata..Lanon.f592282c2fe0f5a042c8743ac98eb923.18,"a",@progbits
	.p2align	2, 0x0
.Lanon.f592282c2fe0f5a042c8743ac98eb923.18:
	.word	.Lanon.f592282c2fe0f5a042c8743ac98eb923.17
	.asciz	"p\000\000\000\240\000\000\000\r\000\000"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.18, 16

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.19,@object
	.section	.rodata..Lanon.f592282c2fe0f5a042c8743ac98eb923.19,"a",@progbits
	.p2align	2, 0x0
.Lanon.f592282c2fe0f5a042c8743ac98eb923.19:
	.word	.Lanon.f592282c2fe0f5a042c8743ac98eb923.0
	.asciz	"s\000\000\000|\001\000\000\t\000\000"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.19, 16

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.20,@object
	.section	.rodata..Lanon.f592282c2fe0f5a042c8743ac98eb923.20,"a",@progbits
	.p2align	2, 0x0
.Lanon.f592282c2fe0f5a042c8743ac98eb923.20:
	.word	.Lanon.f592282c2fe0f5a042c8743ac98eb923.0
	.asciz	"s\000\000\000^\002\000\000!\000\000"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.20, 16

	.type	.Lanon.f592282c2fe0f5a042c8743ac98eb923.21,@object
	.section	.rodata..Lanon.f592282c2fe0f5a042c8743ac98eb923.21,"a",@progbits
	.p2align	2, 0x0
.Lanon.f592282c2fe0f5a042c8743ac98eb923.21:
	.word	.Lanon.f592282c2fe0f5a042c8743ac98eb923.0
	.asciz	"s\000\000\000a\002\000\000\032\000\000"
	.size	.Lanon.f592282c2fe0f5a042c8743ac98eb923.21, 16

	.ident	"rustc version 1.97.0-nightly (8ea53bcd7 2026-07-08) (1.97.0.0)"
	.section	".note.GNU-stack","",@progbits
