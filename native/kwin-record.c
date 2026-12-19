#define _GNU_SOURCE
#include <ctype.h>
#include <errno.h>
#include <inttypes.h>
#include <math.h>
#include <poll.h>
#include <signal.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/prctl.h>
#include <sys/signalfd.h>
#include <sys/wait.h>
#include <unistd.h>
#include <wayland-client.h>

#include "zkde-screencast-unstable-v1-client-protocol.h"

enum { EXIT_USAGE = 64, EXIT_STREAM_FAILED = 2, EXIT_RECORDER_MISSING = 127 };
enum { SCREENCAST_VERSION = 6, REGION_SINCE_VERSION = 3, POINTER_EMBEDDED = 2 };

typedef struct {
  struct zkde_screencast_unstable_v1 *screencast;
  uint32_t screencast_version;
  uint64_t object_serial;
  int has_serial;
  uint32_t node;
  int created;
  int closed;
  char failure[256];
} StreamState;

typedef struct {
  int x;
  int y;
  unsigned width;
  unsigned height;
  double scale;
  const char *output_path;
  const char *audio_device;
  const char *microphone_device;
} RecordRequest;

static void on_global(void *data, struct wl_registry *registry, uint32_t name, const char *interface,
                      uint32_t version) {
  StreamState *state = data;
  if (strcmp(interface, zkde_screencast_unstable_v1_interface.name) == 0) {
    state->screencast_version = version < SCREENCAST_VERSION ? version : SCREENCAST_VERSION;
    state->screencast =
        wl_registry_bind(registry, name, &zkde_screencast_unstable_v1_interface, state->screencast_version);
  }
}

static void on_global_remove(void *data, struct wl_registry *registry, uint32_t name) {
  (void)data;
  (void)registry;
  (void)name;
}

static const struct wl_registry_listener registry_listener = {on_global, on_global_remove};

static void on_closed(void *data, struct zkde_screencast_stream_unstable_v1 *stream) {
  (void)stream;
  ((StreamState *)data)->closed = 1;
}

static void on_created(void *data, struct zkde_screencast_stream_unstable_v1 *stream, uint32_t node) {
  (void)stream;
  StreamState *state = data;
  state->node = node;
  state->created = 1;
}

static void on_failed(void *data, struct zkde_screencast_stream_unstable_v1 *stream, const char *error) {
  (void)stream;
  StreamState *state = data;
  snprintf(state->failure, sizeof state->failure, "%s", error && *error ? error : "stream refused by KWin");
}

static void on_serial(void *data, struct zkde_screencast_stream_unstable_v1 *stream, uint32_t high, uint32_t low) {
  (void)stream;
  StreamState *state = data;
  state->object_serial = ((uint64_t)high << 32) | low;
  state->has_serial = 1;
}

static const struct zkde_screencast_stream_unstable_v1_listener stream_listener = {on_closed, on_created, on_failed,
                                                                                   on_serial};

static int is_safe_device_name(const char *name) {
  if (!*name) {
    return 0;
  }
  for (const char *letter = name; *letter; letter++) {
    if (!isalnum((unsigned char)*letter) && !strchr("_.:@-", *letter)) {
      return 0;
    }
  }
  return 1;
}

static int parse_request(int argc, char **argv, RecordRequest *request) {
  if ((argc != 8 && argc != 9) || !is_safe_device_name(argv[7]) || (argc == 9 && !is_safe_device_name(argv[8]))) {
    return -1;
  }
  char *end = NULL;
  long values[4];
  for (int index = 0; index < 4; index++) {
    errno = 0;
    values[index] = strtol(argv[index + 1], &end, 10);
    if (errno || *end || end == argv[index + 1]) {
      return -1;
    }
  }
  request->scale = strtod(argv[5], &end);
  if (*end || !(request->scale > 0 && request->scale <= 8) || values[2] < 2 || values[3] < 2 || values[2] > 65536 ||
      values[3] > 65536 || labs(values[0]) > 65536 || labs(values[1]) > 65536 || strchr(argv[6], '"')) {
    return -1;
  }
  request->x = (int)values[0];
  request->y = (int)values[1];
  request->width = (unsigned)values[2];
  request->height = (unsigned)values[3];
  request->output_path = argv[6];
  request->audio_device = argv[7];
  request->microphone_device = argc == 9 ? argv[8] : NULL;
  return 0;
}

static unsigned even_pixels(unsigned logical, double scale) {
  unsigned pixels = (unsigned)lround(logical * scale) & ~1u;
  return pixels < 2 ? 2 : pixels;
}

enum { MAX_ARGUMENTS = 112 };

typedef struct {
  const char *values[MAX_ARGUMENTS];
  int count;
} ArgumentList;

static void append(ArgumentList *list, const char *first, ...) {
  va_list rest;
  va_start(rest, first);
  for (const char *value = first; value; value = va_arg(rest, const char *)) {
    if (list->count < MAX_ARGUMENTS - 1) {
      list->values[list->count++] = value;
    }
  }
  va_end(rest);
}

static void append_audio_source(ArgumentList *list, const char *device, const char *destination) {
  append(list, "pulsesrc", device, "do-timestamp=true", "provide-clock=false", "slave-method=re-timestamp", "!",
         "audioconvert", "!", "audioresample", "!", "audio/x-raw,rate=48000,channels=2", "!", "queue",
         "max-size-time=0", "max-size-buffers=0", "max-size-bytes=0", "!", destination, NULL);
}

static pid_t start_recorder(const StreamState *state, const RecordRequest *request, const sigset_t *original_mask) {
  char source[96];
  char caps[128];
  char location[4200];
  char audio_device[320];
  char microphone_device[320];
  if (state->has_serial) {
    snprintf(source, sizeof source, "target-object=%" PRIu64, state->object_serial);
  } else {
    snprintf(source, sizeof source, "path=%u", state->node);
  }
  snprintf(caps, sizeof caps, "video/x-raw,format=I420,width=%u,height=%u,framerate=60/1", even_pixels(request->width, request->scale),
           even_pixels(request->height, request->scale));
  snprintf(location, sizeof location, "location=\"%s\"", request->output_path);
  snprintf(audio_device, sizeof audio_device, "device=%s", request->audio_device);

  ArgumentList arguments = {0};
  append(&arguments, "gst-launch-1.0", "-e", "-q", "pipewiresrc", source, "do-timestamp=true", "keepalive-time=500",
         "always-copy=true", "!", "videoconvert", "n-threads=0", "!", "videoscale", "!", "videorate", "!", caps, "!",
         "x264enc", "speed-preset=veryfast", "pass=qual", "quantizer=16", "bitrate=100000", "key-int-max=120", "!",
         "queue", "max-size-time=0", "max-size-buffers=0", "max-size-bytes=0", "!", "mp4mux", "name=mux",
         "faststart=true", "!", "filesink", location, NULL);
  if (request->microphone_device) {
    snprintf(microphone_device, sizeof microphone_device, "device=%s", request->microphone_device);
    append(&arguments, "audiomixer", "name=mix", "latency=50000000", "!", NULL);
  }
  append(&arguments, "avenc_aac", "name=audio_encoder", "bitrate=192000", "!", "queue", "max-size-time=0", "max-size-buffers=0",
         "max-size-bytes=0", "!", "mux.", NULL);
  const char *audio_destination = request->microphone_device ? "mix." : "audio_encoder.";
  append_audio_source(&arguments, audio_device, audio_destination);
  if (request->microphone_device) {
    append_audio_source(&arguments, microphone_device, audio_destination);
  }

  pid_t child = fork();
  if (child != 0) {
    return child;
  }
  prctl(PR_SET_PDEATHSIG, SIGKILL);
  sigprocmask(SIG_SETMASK, original_mask, NULL);
  execvp(arguments.values[0], (char *const *)arguments.values);
  fprintf(stderr, "gst-launch-1.0: %s\n", strerror(errno));
  _exit(EXIT_RECORDER_MISSING);
}

static int exit_code_of(int status) {
  if (WIFEXITED(status)) {
    return WEXITSTATUS(status);
  }
  return EXIT_STREAM_FAILED;
}

static int follow_recorder(struct wl_display *display, StreamState *state, pid_t recorder, int signals) {
  int stopping = 0;
  for (;;) {
    while (wl_display_prepare_read(display) != 0) {
      wl_display_dispatch_pending(display);
    }
    wl_display_flush(display);
    struct pollfd watched[2] = {{.fd = wl_display_get_fd(display), .events = POLLIN},
                                {.fd = signals, .events = POLLIN}};
    if (poll(watched, 2, -1) < 0 && errno != EINTR) {
      wl_display_cancel_read(display);
      kill(recorder, SIGINT);
      break;
    }
    if (watched[0].revents & POLLIN) {
      wl_display_read_events(display);
      wl_display_dispatch_pending(display);
    } else {
      wl_display_cancel_read(display);
    }
    if (watched[0].revents & (POLLERR | POLLHUP)) {
      state->closed = 1;
    }
    if (watched[1].revents & POLLIN) {
      struct signalfd_siginfo received;
      if (read(signals, &received, sizeof received) == sizeof received) {
        if (received.ssi_signo == SIGCHLD) {
          int status = 0;
          if (waitpid(recorder, &status, WNOHANG) == recorder) {
            return exit_code_of(status);
          }
        } else if (!stopping) {
          stopping = 1;
          kill(recorder, SIGINT);
        }
      }
    }
    if (state->closed && !stopping) {
      stopping = 1;
      kill(recorder, SIGINT);
    }
  }
  int status = 0;
  waitpid(recorder, &status, 0);
  return exit_code_of(status);
}

int main(int argc, char **argv) {
  RecordRequest request;
  if (parse_request(argc, argv, &request) < 0) {
    fputs("usage: kwin-record x y width height scale output.mp4 audio-device [microphone-device]\n", stderr);
    return EXIT_USAGE;
  }
  prctl(PR_SET_PDEATHSIG, SIGINT);

  sigset_t handled;
  sigset_t original_mask;
  sigemptyset(&handled);
  sigaddset(&handled, SIGINT);
  sigaddset(&handled, SIGTERM);
  sigaddset(&handled, SIGCHLD);
  sigprocmask(SIG_BLOCK, &handled, &original_mask);
  int signals = signalfd(-1, &handled, SFD_CLOEXEC);

  struct wl_display *display = wl_display_connect(NULL);
  if (!display || signals < 0) {
    fputs("cannot reach the Wayland compositor\n", stderr);
    return EXIT_STREAM_FAILED;
  }
  StreamState state = {0};
  struct wl_registry *registry = wl_display_get_registry(display);
  wl_registry_add_listener(registry, &registry_listener, &state);
  wl_display_roundtrip(display);
  if (!state.screencast || state.screencast_version < REGION_SINCE_VERSION) {
    fputs("KWin does not offer region screencasts\n", stderr);
    return EXIT_STREAM_FAILED;
  }

  struct zkde_screencast_stream_unstable_v1 *stream =
      zkde_screencast_unstable_v1_stream_region(state.screencast, request.x, request.y, request.width, request.height,
                                                wl_fixed_from_double(request.scale), POINTER_EMBEDDED);
  zkde_screencast_stream_unstable_v1_add_listener(stream, &stream_listener, &state);
  while (!state.created && !state.failure[0] && !state.closed) {
    if (wl_display_dispatch(display) < 0) {
      snprintf(state.failure, sizeof state.failure, "lost the Wayland connection");
    }
  }
  if (!state.created) {
    fprintf(stderr, "%s\n", state.failure[0] ? state.failure : "stream closed by KWin");
    return EXIT_STREAM_FAILED;
  }

  pid_t recorder = start_recorder(&state, &request, &original_mask);
  if (recorder < 0) {
    perror("fork");
    return EXIT_STREAM_FAILED;
  }
  puts("recording");
  fflush(stdout);

  int exit_code = follow_recorder(display, &state, recorder, signals);
  zkde_screencast_stream_unstable_v1_close(stream);
  wl_display_flush(display);
  wl_display_disconnect(display);
  return exit_code;
}
