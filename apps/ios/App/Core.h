// The Rust game core's C interface: crates/client/src/ffi.rs.
#include <stddef.h>
#include <stdint.h>

typedef struct Client Client;

Client *sb_new(uint32_t seed_lo, uint32_t seed_hi);
void sb_text(Client *c, const uint8_t *ptr, size_t len);
void sb_binary(Client *c, const uint8_t *ptr, size_t len);
void sb_restore(Client *c, const uint8_t *ptr, size_t len);
void sb_cycle_strategy(Client *c);
void sb_strategy(Client *c, uint32_t index);
void sb_skin(Client *c, uint32_t skin);
void sb_mode(Client *c, uint32_t mode, uint32_t name);
void sb_demo(Client *c, uint32_t name, uint32_t seed);
void sb_viewport(Client *c, float w, float h);
float sb_steer(Client *c, float dx, float dy);
void sb_auto_chute(Client *c);
void sb_chute(Client *c, int32_t to);
void sb_emote(Client *c, uint32_t e);
void sb_frame(Client *c, double dt);
size_t sb_send(Client *c);
uint32_t sb_sound(Client *c);
void sb_name(Client *c, uint32_t n);
const uint8_t *sb_ptr(Client *c, uint32_t kind);
size_t sb_len(Client *c, uint32_t kind);
