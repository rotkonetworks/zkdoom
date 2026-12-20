#pragma once
_Noreturn void __pvm_assert_fail(void);
#define assert(x) ((x) ? (void)0 : __pvm_assert_fail())
