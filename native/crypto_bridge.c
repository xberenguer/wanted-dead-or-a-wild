/* Wanted's opaque Rust ABI; upstream primitive code remains unmodified. */
#include "wanted_crypto/prefix.h"
#include "wanted_crypto/mbedtls/ctr_drbg.h"
#include "wanted_crypto/mbedtls/platform_util.h"
#include <stddef.h>
#include <stdint.h>

_Static_assert(sizeof(mbedtls_ctr_drbg_context) <= 1024, "Rust context storage too small");
_Static_assert(_Alignof(mbedtls_ctr_drbg_context) <= 16, "Rust context alignment too small");
_Static_assert(MBEDTLS_CTR_DRBG_MAX_REQUEST >= 1024, "action buffer exceeds DRBG request");
_Static_assert(MBEDTLS_CTR_DRBG_ENTROPY_LEN == 48, "entropy configuration changed");
_Static_assert(MBEDTLS_CTR_DRBG_KEYSIZE == 32, "outcome generator must use AES-256");

uint32_t wanted_rng_bridge_abi(void) { return 1; }
size_t wanted_rng_bridge_context_size(void) { return sizeof(mbedtls_ctr_drbg_context); }
void wanted_rng_bridge_init(void *storage) { mbedtls_ctr_drbg_init(storage); }
int wanted_rng_bridge_seed(void *storage,
                           int (*entropy)(void *, unsigned char *, size_t),
                           void *source) {
    static const unsigned char personal[] = "wanted-round/outcomes/v1";
    mbedtls_ctr_drbg_context *context = storage;
    mbedtls_ctr_drbg_set_entropy_len(context, 48);
    int result = mbedtls_ctr_drbg_set_nonce_len(context, 0);
    if (result != 0) return result;
    result = mbedtls_ctr_drbg_seed(context, entropy, source, personal, sizeof(personal) - 1);
    if (result == 0) mbedtls_ctr_drbg_set_prediction_resistance(context, MBEDTLS_CTR_DRBG_PR_ON);
    return result;
}
int wanted_rng_bridge_generate(void *storage, unsigned char *output) {
    return mbedtls_ctr_drbg_random(storage, output, 1024);
}
void wanted_rng_bridge_free(void *storage) { mbedtls_ctr_drbg_free(storage); }
void wanted_rng_bridge_wipe(void *storage, size_t size) { mbedtls_platform_zeroize(storage, size); }

#if defined(WANTED_RNG_SELF_TEST)
#include "wanted_crypto/mbedtls/aes.h"
/* Self-tests keep their return codes but require no hosted stdout/newlib I/O. */
int wanted_rng_selftest_printf(const char *format, ...) { (void)format; return 0; }
int wanted_rng_bridge_self_test(void) {
    int result = mbedtls_aes_self_test(0);
    return result == 0 ? mbedtls_ctr_drbg_self_test(0) : result;
}
#endif
