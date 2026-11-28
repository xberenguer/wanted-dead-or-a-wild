	.file	"wanted_text_xtensa_check.2a49fa0d379f07e7-cgu.0"
	.literal_position
	.literal .LCPI0_0, 7328
	.text
	.section	.text.wanted_text_actor_bytes,"ax",@progbits
	.global	wanted_text_actor_bytes
	.p2align	2
	.type	wanted_text_actor_bytes,@function
wanted_text_actor_bytes:
	entry	a1, 32
	l32r	a2, .LCPI0_0
	retw.n
.Lfunc_end0:
	.size	wanted_text_actor_bytes, .Lfunc_end0-wanted_text_actor_bytes

	.literal_position
	.literal .LCPI1_0, 239440
	.literal .LCPI1_1, memset
	.literal .LCPI1_2, 230888
	.literal .LCPI1_3, 223440
	.literal .LCPI1_4, 215992
	.literal .LCPI1_5, 208544
	.literal .LCPI1_6, 201096
	.literal .LCPI1_7, 193648
	.literal .LCPI1_8, 186200
	.literal .LCPI1_9, 178752
	.literal .LCPI1_10, 171304
	.literal .LCPI1_11, 163856
	.literal .LCPI1_12, 156408
	.literal .LCPI1_13, 148960
	.literal .LCPI1_14, 141512
	.literal .LCPI1_15, 134064
	.literal .LCPI1_16, 126616
	.literal .LCPI1_17, 119168
	.literal .LCPI1_18, 111720
	.literal .LCPI1_19, 104272
	.literal .LCPI1_20, 96824
	.literal .LCPI1_21, 89376
	.literal .LCPI1_22, 81928
	.literal .LCPI1_23, 74480
	.literal .LCPI1_24, 67032
	.literal .LCPI1_25, 59588
	.literal .LCPI1_26, 59584
	.literal .LCPI1_27, 52140
	.literal .LCPI1_28, 52136
	.literal .LCPI1_29, 44692
	.literal .LCPI1_30, 44688
	.literal .LCPI1_31, 37244
	.literal .LCPI1_32, 37240
	.literal .LCPI1_33, 29796
	.literal .LCPI1_34, 29792
	.literal .LCPI1_35, 22348
	.literal .LCPI1_36, 22344
	.literal .LCPI1_37, 14900
	.literal .LCPI1_38, 14896
	.literal .LCPI1_39, 7452
	.literal .LCPI1_40, 7448
	.literal .LCPI1_41, 238368
	.literal .LCPI1_42, .Lanon.2b9dc6d62b19dacaa3bd7e82c22a9400.0
	.literal .LCPI1_43, 239396
	.literal .LCPI1_44, memset
	.literal .LCPI1_45, 239568
	.literal .LCPI1_46, 239392
	.literal .LCPI1_47, 239576
	.literal .LCPI1_48, 238352
	.literal .LCPI1_49, 239588
	.section	.text.wanted_text_actor_bytes,"ax",@progbits
	.section	.text.wanted_text_initialize,"ax",@progbits
	.global	wanted_text_initialize
	.p2align	2
	.type	wanted_text_initialize,@function
wanted_text_initialize:
	entry	a1, 32
	l32r	a8, .LCPI1_0
	add.n	a10, a2, a8
	movi.n	a7, 0
	movi	a12, 128
	l32r	a8, .LCPI1_1
	mov.n	a11, a7
	callx8	a8
	l32r	a8, .LCPI1_2
	add.n	a8, a2, a8
	movi.n	a6, -1
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_3
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_4
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_5
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_6
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_7
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_8
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_9
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_10
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_11
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_12
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_13
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_14
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_15
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_16
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_17
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_18
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_19
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_20
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_21
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_22
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_23
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_24
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_25
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_26
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_27
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_28
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_29
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_30
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_31
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_32
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_33
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_34
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_35
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_36
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_37
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_38
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_39
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_40
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	s32i.n	a6, a2, 4
	s32i.n	a6, a2, 0
	l32r	a8, .LCPI1_41
	add.n	a8, a2, a8
	l32r	a12, .LCPI1_42
	l32i.n	a9, a12, 12
	l32i.n	a10, a12, 8
	l32i.n	a11, a12, 4
	l32i.n	a12, a12, 0
.LBB1_1:
	add.n	a13, a8, a7
	s32i.n	a9, a13, 12
	s32i.n	a10, a13, 8
	s32i.n	a11, a13, 4
	s32i.n	a12, a13, 0
	addi	a7, a7, 16
	movi	a13, 1024
	bne	a7, a13, .LBB1_1
	l32r	a8, .LCPI1_43
	add.n	a10, a2, a8
	movi	a11, 255
	movi.n	a12, 44
	l32r	a8, .LCPI1_44
	callx8	a8
	l32r	a8, .LCPI1_45
	add.n	a8, a2, a8
	movi.n	a9, 0
	s32i.n	a9, a8, 4
	s32i.n	a9, a8, 0
	l32r	a8, .LCPI1_46
	add.n	a8, a2, a8
	s32i.n	a9, a8, 0
	l32r	a8, .LCPI1_47
	add.n	a8, a2, a8
	s32i.n	a9, a8, 0
	l32r	a8, .LCPI1_48
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI1_49
	add.n	a8, a2, a8
	s8i	a9, a8, 0
	movi.n	a2, 1
	retw.n
.Lfunc_end1:
	.size	wanted_text_initialize, .Lfunc_end1-wanted_text_initialize

	.section	.text.wanted_text_owners_alignment,"ax",@progbits
	.global	wanted_text_owners_alignment
	.p2align	2
	.type	wanted_text_owners_alignment,@function
wanted_text_owners_alignment:
	entry	a1, 32
	movi.n	a2, 8
	retw.n
.Lfunc_end2:
	.size	wanted_text_owners_alignment, .Lfunc_end2-wanted_text_owners_alignment

	.literal_position
	.literal .LCPI3_0, 239592
	.section	.text.wanted_text_owners_alignment,"ax",@progbits
	.section	.text.wanted_text_owners_bytes,"ax",@progbits
	.global	wanted_text_owners_bytes
	.p2align	2
	.type	wanted_text_owners_bytes,@function
wanted_text_owners_bytes:
	entry	a1, 32
	l32r	a2, .LCPI3_0
	retw.n
.Lfunc_end3:
	.size	wanted_text_owners_bytes, .Lfunc_end3-wanted_text_owners_bytes

	.type	.Lanon.2b9dc6d62b19dacaa3bd7e82c22a9400.0,@object
	.section	.rodata.cst16,"aM",@progbits,16
	.p2align	3, 0x0
.Lanon.2b9dc6d62b19dacaa3bd7e82c22a9400.0:
	.asciz	"\000\000\000\000\000\000\000\000\000\000\000\000\377\377"
	.space	1
	.size	.Lanon.2b9dc6d62b19dacaa3bd7e82c22a9400.0, 16

	.ident	"rustc version 1.97.0-nightly (8ea53bcd7 2026-07-08) (1.97.0.0)"
	.section	".note.GNU-stack","",@progbits
