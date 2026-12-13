#define MINIAUDIO_IMPLEMENTATION
#include "miniaudio.h"

#include <stdlib.h>
#include <string.h>

typedef void (*th08_fill_fn)(void *user, float *out, ma_uint32 frames, ma_uint32 channels);

typedef struct {
    ma_device device;
    th08_fill_fn fill;
    void *user;
    ma_uint32 channels;
} th08_miniaudio_ctx;

static void th08_data_callback(ma_device *device, void *out, const void *in, ma_uint32 frames)
{
    th08_miniaudio_ctx *ctx = (th08_miniaudio_ctx *)device->pUserData;
    (void)in;
    if (ctx == NULL || out == NULL || ctx->fill == NULL) {
        if (out != NULL) {
            memset(out, 0, (size_t)frames * 2 * sizeof(float));
        }
        return;
    }
    ctx->fill(ctx->user, (float *)out, frames, ctx->channels);
}

void *th08_miniaudio_start(ma_uint32 sample_rate, ma_uint32 channels, ma_uint32 period_frames,
                            th08_fill_fn fill, void *user)
{
    if (channels != 2 || fill == NULL) {
        return NULL;
    }
    th08_miniaudio_ctx *ctx = (th08_miniaudio_ctx *)calloc(1, sizeof(*ctx));
    if (ctx == NULL) {
        return NULL;
    }
    ctx->fill = fill;
    ctx->user = user;
    ctx->channels = channels;

    ma_device_config cfg = ma_device_config_init(ma_device_type_playback);
    cfg.playback.format = ma_format_f32;
    cfg.playback.channels = channels;
    cfg.sampleRate = sample_rate;
    cfg.periodSizeInFrames = period_frames;
    cfg.dataCallback = th08_data_callback;
    cfg.pUserData = ctx;

    if (ma_device_init(NULL, &cfg, &ctx->device) != MA_SUCCESS) {
        free(ctx);
        return NULL;
    }
    if (ma_device_start(&ctx->device) != MA_SUCCESS) {
        ma_device_uninit(&ctx->device);
        free(ctx);
        return NULL;
    }
    return ctx;
}

void th08_miniaudio_stop(void *handle)
{
    th08_miniaudio_ctx *ctx = (th08_miniaudio_ctx *)handle;
    if (ctx == NULL) {
        return;
    }
    ma_device_stop(&ctx->device);
    ma_device_uninit(&ctx->device);
    free(ctx);
}
