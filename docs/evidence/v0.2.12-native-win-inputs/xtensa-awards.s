	.file	"wanted_native_award_check.bc883e6687112cb-cgu.0"
	.section	.text.wanted_awards_bytes,"ax",@progbits
	.global	wanted_awards_bytes
	.p2align	2
	.type	wanted_awards_bytes,@function
wanted_awards_bytes:
	entry	a1, 32
	movi	a2, 736
	retw.n
.Lfunc_end0:
	.size	wanted_awards_bytes, .Lfunc_end0-wanted_awards_bytes

	.literal_position
	.literal .LCPI1_0, _RNvMNtCsdMjXiHYz3Ey_12wanted_round10win_eventsNtB2_6Awards9from_game
	.section	.text.wanted_awards_bytes,"ax",@progbits
	.section	.text.wanted_awards_valid,"ax",@progbits
	.global	wanted_awards_valid
	.p2align	2
	.type	wanted_awards_valid,@function
wanted_awards_valid:
	entry	a1, 784
	mov.n	a11, a2
	addi	a10, a1, 8
	l32r	a8, .LCPI1_0
	callx8	a8
	l32i.n	a8, a1, 12
	l32i.n	a9, a1, 8
	and	a8, a9, a8
	movi.n	a9, -1
	bne	a8, a9, .LBB1_2
	movi.n	a2, 0
	retw.n
.LBB1_2:
	movi.n	a2, 1
	retw.n
.Lfunc_end1:
	.size	wanted_awards_valid, .Lfunc_end1-wanted_awards_valid

	.literal_position
	.literal .LCPI2_0, _RNvMNtCsdMjXiHYz3Ey_12wanted_round10win_eventsNtB2_6Awards9from_game
	.literal .LCPI2_1, memcpy
	.literal .LCPI2_2, _RNvMNtCsdMjXiHYz3Ey_12wanted_round10win_eventsNtB2_6Awards10text_input
	.section	.text.wanted_awards_valid,"ax",@progbits
	.section	.text.wanted_group_text_valid,"ax",@progbits
	.global	wanted_group_text_valid
	.p2align	2
	.type	wanted_group_text_valid,@function
wanted_group_text_valid:
	entry	a1, 1600
	mov.n	a11, a2
	addi	a10, a1, 8
	l32r	a8, .LCPI2_0
	callx8	a8
	l32i.n	a8, a1, 12
	l32i.n	a9, a1, 8
	and	a8, a9, a8
	beqi	a8, -1, .LBB2_4
	movi	a8, 744
	add.n	a8, a1, a8
	addi	a6, a8, 0
	addi	a11, a1, 8
	movi	a12, 736
	l32r	a8, .LCPI2_1
	mov.n	a10, a6
	callx8	a8
	movi	a8, 1480
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a7, 0
	l32r	a8, .LCPI2_2
	mov.n	a11, a6
	mov.n	a12, a7
	callx8	a8
	movi	a8, 1484
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 1480
	add.n	a9, a1, a9
	l32i.n	a9, a9, 0
	and	a8, a9, a8
	movi.n	a9, -1
	beq	a8, a9, .LBB2_3
	movi.n	a7, 1
.LBB2_3:
	movi.n	a8, 1
	and	a2, a7, a8
	retw.n
.LBB2_4:
	movi.n	a7, 0
	movi.n	a8, 1
	and	a2, a7, a8
	retw.n
.Lfunc_end2:
	.size	wanted_group_text_valid, .Lfunc_end2-wanted_group_text_valid

	.section	.text.wanted_native_award_bytes,"ax",@progbits
	.global	wanted_native_award_bytes
	.p2align	2
	.type	wanted_native_award_bytes,@function
wanted_native_award_bytes:
	entry	a1, 32
	movi	a2, 880
	retw.n
.Lfunc_end3:
	.size	wanted_native_award_bytes, .Lfunc_end3-wanted_native_award_bytes

	.literal_position
	.literal .LCPI4_0, 4184
	.section	.text.wanted_native_award_bytes,"ax",@progbits
	.section	.text.wanted_native_session_bytes,"ax",@progbits
	.global	wanted_native_session_bytes
	.p2align	2
	.type	wanted_native_session_bytes,@function
wanted_native_session_bytes:
	entry	a1, 32
	l32r	a2, .LCPI4_0
	retw.n
.Lfunc_end4:
	.size	wanted_native_session_bytes, .Lfunc_end4-wanted_native_session_bytes

	.literal_position
	.literal .LCPI5_0, 7552
	.section	.text.wanted_native_session_bytes,"ax",@progbits
	.section	.text.wanted_text_actor_bytes,"ax",@progbits
	.global	wanted_text_actor_bytes
	.p2align	2
	.type	wanted_text_actor_bytes,@function
wanted_text_actor_bytes:
	entry	a1, 32
	l32r	a2, .LCPI5_0
	retw.n
.Lfunc_end5:
	.size	wanted_text_actor_bytes, .Lfunc_end5-wanted_text_actor_bytes

	.literal_position
	.literal .LCPI6_0, 246760
	.section	.text.wanted_text_actor_bytes,"ax",@progbits
	.section	.text.wanted_text_owners_bytes,"ax",@progbits
	.global	wanted_text_owners_bytes
	.p2align	2
	.type	wanted_text_owners_bytes,@function
wanted_text_owners_bytes:
	entry	a1, 32
	l32r	a2, .LCPI6_0
	retw.n
.Lfunc_end6:
	.size	wanted_text_owners_bytes, .Lfunc_end6-wanted_text_owners_bytes

	.literal_position
	.literal .LCPI7_0, 1071749529
	.literal .LCPI7_1, -1717986918
	.literal .LCPI7_2, 1071644672
	.literal .LCPI7_3, 1069128089
	.literal .LCPI7_4, _RNvNtNtCsdMjXiHYz3Ey_12wanted_round17text_presentation9placement9from_mask
	.section	.text.wanted_text_owners_bytes,"ax",@progbits
	.section	.text.wanted_text_position_valid,"ax",@progbits
	.global	wanted_text_position_valid
	.p2align	2
	.type	wanted_text_position_valid,@function
wanted_text_position_valid:
	entry	a1, 112
	mov.n	a11, a2
	l32r	a8, .LCPI7_0
	s32i.n	a8, a1, 44
	l32r	a8, .LCPI7_1
	s32i.n	a8, a1, 40
	l32r	a9, .LCPI7_2
	s32i.n	a9, a1, 52
	movi.n	a2, 0
	s32i.n	a2, a1, 48
	l32r	a9, .LCPI7_3
	s32i	a9, a1, 76
	s32i	a8, a1, 72
	s32i	a2, a1, 68
	s32i	a2, a1, 64
	s32i.n	a2, a1, 60
	s32i.n	a2, a1, 56
	addi	a10, a1, 0
	addi	a12, a1, 40
	addi	a13, a1, 56
	l32r	a8, .LCPI7_4
	callx8	a8
	l8ui	a8, a1, 0
	bne	a8, a2, .LBB7_2
	movi.n	a2, 1
.LBB7_2:
	retw.n
.Lfunc_end7:
	.size	wanted_text_position_valid, .Lfunc_end7-wanted_text_position_valid

	.ident	"rustc version 1.97.0-nightly (8ea53bcd7 2026-07-08) (1.97.0.0)"
	.section	".note.GNU-stack","",@progbits
