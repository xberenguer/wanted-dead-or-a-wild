	.file	"wanted_renderer_admission_check.f981c226027a7b3a-cgu.0"
	.section	.text.wanted_cursor_bytes,"ax",@progbits
	.global	wanted_cursor_bytes
	.p2align	2
	.type	wanted_cursor_bytes,@function
wanted_cursor_bytes:
	entry	a1, 32
	movi.n	a2, 40
	retw.n
.Lfunc_end0:
	.size	wanted_cursor_bytes, .Lfunc_end0-wanted_cursor_bytes

	.literal_position
	.literal .LCPI1_0, _RNvMs3_NtCsjJ35ykBksse_12wanted_round18renderer_admissionNtB5_10Dispatcher5admit
	.section	.text.wanted_cursor_bytes,"ax",@progbits
	.section	.text.wanted_dispatcher_admit,"ax",@progbits
	.global	wanted_dispatcher_admit
	.p2align	2
	.type	wanted_dispatcher_admit,@function
wanted_dispatcher_admit:
	entry	a1, 32
	mov.n	a14, a6
	mov.n	a13, a5
	mov.n	a12, a4
	mov.n	a11, a3
	mov.n	a10, a2
	l32r	a8, .LCPI1_0
	callx8	a8
	movi.n	a8, 1
	and	a8, a10, a8
	movi.n	a9, 0
	bne	a8, a9, .LBB1_2
	movi.n	a11, -1
.LBB1_2:
	mov.n	a2, a11
	retw.n
.Lfunc_end1:
	.size	wanted_dispatcher_admit, .Lfunc_end1-wanted_dispatcher_admit

	.section	.text.wanted_dispatcher_bytes,"ax",@progbits
	.global	wanted_dispatcher_bytes
	.p2align	2
	.type	wanted_dispatcher_bytes,@function
wanted_dispatcher_bytes:
	entry	a1, 32
	movi	a2, 932
	retw.n
.Lfunc_end2:
	.size	wanted_dispatcher_bytes, .Lfunc_end2-wanted_dispatcher_bytes

	.literal_position
	.literal .LCPI3_0, _RNvMs3_NtCsjJ35ykBksse_12wanted_round18renderer_admissionNtB5_10Dispatcher3new
	.literal .LCPI3_1, memcpy
	.section	.text.wanted_dispatcher_bytes,"ax",@progbits
	.section	.text.wanted_dispatcher_new,"ax",@progbits
	.global	wanted_dispatcher_new
	.p2align	2
	.type	wanted_dispatcher_new,@function
wanted_dispatcher_new:
	entry	a1, 976
	mov.n	a12, a4
	mov.n	a11, a3
	addi	a10, a1, 4
	l32r	a8, .LCPI3_0
	callx8	a8
	l8ui	a8, a1, 4
	beqz	a8, .LBB3_2
	movi.n	a8, 0
	s32i.n	a8, a2, 0
	retw.n
.LBB3_2:
	addi.n	a10, a2, 4
	addi	a8, a1, 4
	addi.n	a11, a8, 4
	movi	a12, 932
	l32r	a8, .LCPI3_1
	callx8	a8
	movi.n	a8, 1
	s32i.n	a8, a2, 0
	retw.n
.Lfunc_end3:
	.size	wanted_dispatcher_new, .Lfunc_end3-wanted_dispatcher_new

	.literal_position
	.literal .LCPI4_0, .Lanon.947b81867eeb5f4b080d5bd5f21596e4.1
	.literal .LCPI4_1, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI4_2, .Lanon.947b81867eeb5f4b080d5bd5f21596e4.2
	.literal .LCPI4_3, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.section	.text.wanted_dispatcher_new,"ax",@progbits
	.section	.text.wanted_dispatcher_next,"ax",@progbits
	.global	wanted_dispatcher_next
	.p2align	2
	.type	wanted_dispatcher_next,@function
wanted_dispatcher_next:
	entry	a1, 32
	l32i.n	a10, a3, 24
	movi.n	a8, 10
	bltu	a8, a10, .LBB4_5
	movi.n	a8, 84
	mull	a8, a10, a8
	add.n	a8, a2, a8
	l32i	a9, a8, 88
	l32i.n	a10, a3, 28
	bne	a10, a9, .LBB4_3
	movi	a2, 255
	retw.n
.LBB4_3:
	movi.n	a9, 79
	bltu	a9, a10, .LBB4_6
	addi.n	a8, a8, 8
	add.n	a8, a8, a10
	l8ui	a2, a8, 0
	addi.n	a8, a10, 1
	s32i.n	a8, a3, 28
	retw.n
.LBB4_5:
	movi.n	a11, 11
	l32r	a12, .LCPI4_0
	l32r	a8, .LCPI4_1
	callx8	a8
.LBB4_6:
	movi.n	a11, 80
	l32r	a12, .LCPI4_2
	l32r	a8, .LCPI4_3
	callx8	a8
.Lfunc_end4:
	.size	wanted_dispatcher_next, .Lfunc_end4-wanted_dispatcher_next

	.literal_position
	.literal .LCPI5_0, _RNvMs3_NtCsjJ35ykBksse_12wanted_round18renderer_admissionNtB5_10Dispatcher5begin
	.section	.text.wanted_dispatcher_next,"ax",@progbits
	.section	.text.wanted_dispatcher_start,"ax",@progbits
	.global	wanted_dispatcher_start
	.p2align	2
	.type	wanted_dispatcher_start,@function
wanted_dispatcher_start:
	entry	a1, 96
	mov.n	a11, a2
	movi.n	a2, 0
	s32i.n	a2, a1, 44
	movi.n	a8, 10
	s32i.n	a8, a1, 40
	movi.n	a8, 31
	s32i.n	a8, a1, 48
	movi	a8, 257
	s16i	a8, a1, 56
	movi.n	a8, 3
	s16i	a8, a1, 52
	addi	a10, a1, 0
	movi.n	a12, 7
	addi	a14, a1, 40
	l32r	a8, .LCPI5_0
	mov.n	a13, a2
	callx8	a8
	movi.n	a8, 2
	l8ui	a9, a1, 34
	beq	a9, a8, .LBB5_2
	movi.n	a2, 1
.LBB5_2:
	retw.n
.Lfunc_end5:
	.size	wanted_dispatcher_start, .Lfunc_end5-wanted_dispatcher_start

	.type	.Lanon.947b81867eeb5f4b080d5bd5f21596e4.0,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.947b81867eeb5f4b080d5bd5f21596e4.0:
	.asciz	"/Users/xyz/Documents/Codex/2026-11-26/i-want-to-make-a-simulator/outputs/wanted-round/src/renderer_admission/mod.rs"
	.size	.Lanon.947b81867eeb5f4b080d5bd5f21596e4.0, 116

	.type	.Lanon.947b81867eeb5f4b080d5bd5f21596e4.1,@object
	.section	.rodata..Lanon.947b81867eeb5f4b080d5bd5f21596e4.1,"a",@progbits
	.p2align	2, 0x0
.Lanon.947b81867eeb5f4b080d5bd5f21596e4.1:
	.word	.Lanon.947b81867eeb5f4b080d5bd5f21596e4.0
	.asciz	"s\000\000\000Z\001\000\000\022\000\000"
	.size	.Lanon.947b81867eeb5f4b080d5bd5f21596e4.1, 16

	.type	.Lanon.947b81867eeb5f4b080d5bd5f21596e4.2,@object
	.section	.rodata..Lanon.947b81867eeb5f4b080d5bd5f21596e4.2,"a",@progbits
	.p2align	2, 0x0
.Lanon.947b81867eeb5f4b080d5bd5f21596e4.2:
	.word	.Lanon.947b81867eeb5f4b080d5bd5f21596e4.0
	.asciz	"s\000\000\000^\001\000\000\021\000\000"
	.size	.Lanon.947b81867eeb5f4b080d5bd5f21596e4.2, 16

	.ident	"rustc version 1.97.0-nightly (8ea53bcd7 2026-07-08) (1.97.0.0)"
	.section	".note.GNU-stack","",@progbits
