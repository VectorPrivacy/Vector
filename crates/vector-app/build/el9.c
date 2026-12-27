/* Three symbols newer than RHEL 9 (glibc 2.34, GCC 11), each bound to its older version there. */
#if defined(__x86_64__)
#define LIBM "GLIBC_2.2.5"
#else
#define LIBM "GLIBC_2.17"
#endif

extern double old_hypot(double, double);
extern float old_hypotf(float, float);
extern void old_wait(void *, void *);
__asm__(".symver old_hypot, hypot@" LIBM);
__asm__(".symver old_hypotf, hypotf@" LIBM);
__asm__(".symver old_wait, _ZNSt18condition_variable4waitERSt11unique_lockISt5mutexE@GLIBCXX_3.4.11");

double __wrap_hypot(double x, double y) { return old_hypot(x, y); }
float __wrap_hypotf(float x, float y) { return old_hypotf(x, y); }
/* std::condition_variable::wait(std::unique_lock<std::mutex> &) */
void __wrap__ZNSt18condition_variable4waitERSt11unique_lockISt5mutexE(void *self, void *lock) { old_wait(self, lock); }
