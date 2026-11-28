/*
 * arnet-vad (B377, spraakplan fase 5): onderbreken met je stem. Houdt de spraakdetectie Silero VAD geladen en zegt
 * per stuk microfoongeluid of er nu iemand praat. Zelfde opzet als arnet-parakeet en arnet-kroko: laadt de
 * C-bibliotheek van Sherpa-ONNX v2.0.3 tijdens gebruik en praat via stdin/stdout (geen netwerk). Er wordt niets
 * bewaard: het geluid gaat alleen door de detector.
 *
 * Starten:  arnet-vad <c-api-bibliotheek> <silero_vad.onnx>
 * Antwoord: "KLAAR" of "FOUT\t<reden>" (en stoppen).
 * Vragen:   "BEGIN"                      → opnieuw beginnen (ARIA begint te praten); antwoord "OK"
 *           "AUDIO\t<base64 van 16 kHz mono 16-bit samples>" → antwoord "SPRAAK" of "STIL"
 *           "STOP"                       → klaar; antwoord "OK"
 * Na STOP eerst weer BEGIN. Een te lange regel wordt helemaal weggegooid (antwoord FOUT).
 * Einde van stdin: stoppen.
 */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "c-api.h"

#ifdef _WIN32
#include <fcntl.h>
#include <io.h>
#include <windows.h>
typedef HMODULE lib_t;
static wchar_t *wide(const char *s) {
  int n = MultiByteToWideChar(CP_UTF8, 0, s, -1, NULL, 0);
  wchar_t *w = (wchar_t *)malloc(sizeof(wchar_t) * (n > 0 ? n : 1));
  if (!w) return NULL;
  if (n <= 0 || !MultiByteToWideChar(CP_UTF8, 0, s, -1, w, n)) w[0] = 0;
  return w;
}
static char *utf8(const wchar_t *w) {
  int n = WideCharToMultiByte(CP_UTF8, 0, w, -1, NULL, 0, NULL, NULL);
  char *s = (char *)malloc(n > 0 ? n : 1);
  if (!s) return NULL;
  if (n <= 0 || !WideCharToMultiByte(CP_UTF8, 0, w, -1, s, n, NULL, NULL)) s[0] = 0;
  return s;
}
static lib_t open_lib(const char *path) {
  wchar_t *w = wide(path);
  if (!w) return NULL;
  lib_t h = LoadLibraryExW(w, NULL, LOAD_WITH_ALTERED_SEARCH_PATH);
  free(w);
  return h;
}
static void *sym(lib_t h, const char *name) { return (void *)GetProcAddress(h, name); }
#else
#include <dlfcn.h>
typedef void *lib_t;
static lib_t open_lib(const char *path) { return dlopen(path, RTLD_NOW | RTLD_LOCAL); }
static void *sym(lib_t h, const char *name) { return dlsym(h, name); }
#endif

typedef const SherpaOnnxVoiceActivityDetector *(*create_vad_t)(const SherpaOnnxVadModelConfig *, float);
typedef void (*vad_accept_t)(const SherpaOnnxVoiceActivityDetector *, const float *, int32_t);
typedef int32_t (*vad_int_t)(const SherpaOnnxVoiceActivityDetector *);
typedef void (*vad_void_t)(const SherpaOnnxVoiceActivityDetector *);

static void reply(const char *kind, const char *text) {
  fputs(kind, stdout);
  if (text) {
    fputc('\t', stdout);
    for (const char *p = text; *p; ++p) fputc((*p == '\n' || *p == '\r' || *p == '\t') ? ' ' : *p, stdout);
  }
  fputc('\n', stdout);
  fflush(stdout);
}

/* Base64 → bytes; geeft het aantal bytes terug, of -1 bij ongeldige invoer. */
static long unbase64(const char *in, unsigned char *out) {
  static signed char t[256];
  static int init = 0;
  if (!init) {
    memset(t, -1, sizeof(t));
    const char *a = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    for (int i = 0; i < 64; ++i) t[(unsigned char)a[i]] = (signed char)i;
    init = 1;
  }
  long n = 0;
  int bits = 0;
  unsigned int acc = 0;
  for (const unsigned char *p = (const unsigned char *)in; *p; ++p) {
    if (*p == '=') break;
    if (t[*p] < 0) return -1;
    acc = (acc << 6) | (unsigned int)t[*p];
    bits += 6;
    if (bits >= 8) {
      bits -= 8;
      out[n++] = (unsigned char)((acc >> bits) & 0xFF);
    }
  }
  return n;
}

static int run(int argc, char **argv) {
  if (argc != 3) {
    reply("FOUT", "gebruik: arnet-vad <bibliotheek> <silero_vad.onnx>");
    return 2;
  }
  lib_t lib = open_lib(argv[1]);
  if (!lib) {
    reply("FOUT", "de Sherpa-ONNX-bibliotheek kon niet geladen worden");
    return 1;
  }
  create_vad_t create_vad = (create_vad_t)sym(lib, "SherpaOnnxCreateVoiceActivityDetector");
  vad_accept_t accept = (vad_accept_t)sym(lib, "SherpaOnnxVoiceActivityDetectorAcceptWaveform");
  vad_int_t detected = (vad_int_t)sym(lib, "SherpaOnnxVoiceActivityDetectorDetected");
  vad_int_t empty = (vad_int_t)sym(lib, "SherpaOnnxVoiceActivityDetectorEmpty");
  vad_void_t clear = (vad_void_t)sym(lib, "SherpaOnnxVoiceActivityDetectorClear");
  vad_void_t reset = (vad_void_t)sym(lib, "SherpaOnnxVoiceActivityDetectorReset");
  if (!create_vad || !accept || !detected || !empty || !clear || !reset) {
    reply("FOUT", "de Sherpa-ONNX-bibliotheek mist functies (andere versie?)");
    return 1;
  }
  /* Zelfde instellingen als de meting (tools/spraaktest/echo.py): drempel 0,5, spraak telt na 0,1 s. */
  SherpaOnnxVadModelConfig config;
  memset(&config, 0, sizeof(config));
  config.silero_vad.model = argv[2];
  config.silero_vad.threshold = 0.5f;
  config.silero_vad.min_silence_duration = 0.5f;
  config.silero_vad.min_speech_duration = 0.1f;
  config.silero_vad.window_size = 512;
  config.silero_vad.max_speech_duration = 20.0f;
  config.sample_rate = 16000;
  config.num_threads = 1;
  config.provider = "cpu";
  const SherpaOnnxVoiceActivityDetector *vad = create_vad(&config, 30.0f);
  if (!vad) {
    reply("FOUT", "de spraakdetectie kon niet geladen worden");
    return 1;
  }
  reply("KLAAR", NULL);
  static char line[1 << 22];         /* ±4 MB */
  static unsigned char raw[3 << 20]; /* ±3 MB */
  static float samples[(3 << 20) / 2];
  int open = 0; /* eerst BEGIN */
  while (fgets(line, sizeof(line), stdin)) {
    size_t len = strlen(line);
    if (len && line[len - 1] != '\n' && !feof(stdin)) {
      /* Te lang voor de buffer: de rest van deze regel weggooien, anders wordt die als nieuwe vraag gelezen. */
      int c;
      while ((c = fgetc(stdin)) != EOF && c != '\n') {
      }
      reply("FOUT", "regel te lang");
      continue;
    }
    while (len && (line[len - 1] == '\n' || line[len - 1] == '\r')) line[--len] = 0;
    if (strcmp(line, "BEGIN") == 0) {
      reset(vad);
      open = 1;
      reply("OK", NULL);
      continue;
    }
    if (strcmp(line, "STOP") == 0) {
      reset(vad);
      open = 0;
      reply("OK", NULL);
      continue;
    }
    if (!open) {
      reply("FOUT", "eerst BEGIN");
      continue;
    }
    if (strncmp(line, "AUDIO\t", 6) != 0) {
      reply("FOUT", "onbekende vraag");
      continue;
    }
    long n = unbase64(line + 6, raw);
    if (n < 0) {
      reply("FOUT", "ongeldige audio");
      continue;
    }
    int32_t k = (int32_t)(n / 2);
    for (int32_t i = 0; i < k; ++i) samples[i] = (int16_t)(raw[2 * i] | (raw[2 * i + 1] << 8)) / 32768.0f;
    accept(vad, samples, k);
    /* Alleen "nu spraak": een los kort stukje dat al weer voorbij is (een tik, een stukje echo) telt niet (B377-review).
       Afgesloten stukken worden weggegooid; ARNET bewaart niets. */
    int speech = detected(vad);
    if (!empty(vad)) clear(vad);
    reply(speech ? "SPRAAK" : "STIL", NULL);
  }
  return 0;
}

#ifdef _WIN32
int wmain(int argc, wchar_t **wargv) {
  char **argv = (char **)calloc((size_t)argc + 1, sizeof(char *));
  if (!argv) return 1;
  for (int i = 0; i < argc; ++i) argv[i] = utf8(wargv[i]);
  _setmode(_fileno(stdout), _O_BINARY);
  return run(argc, argv);
}
#else
int main(int argc, char **argv) { return run(argc, argv); }
#endif
