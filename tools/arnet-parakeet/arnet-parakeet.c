/*
 * arnet-parakeet (B373, spraakplan fase 4a): houdt Parakeet TDT v3 geladen zodat ARNET per vraag alleen nog
 * herkent (gemeten: 1,8 s per vraag met telkens opnieuw laden, 0,24 s geladen).
 *
 * Gebruikt de C-bibliotheek uit het Sherpa-ONNX-pakket dat ARNET al downloadt (v2.0.3), via dlopen/LoadLibrary:
 * er hoeft bij het bouwen niets van Sherpa-ONNX aanwezig te zijn behalve c-api.h (dezelfde versie, in deze map).
 * Geen netwerk: ARNET praat met dit programma via stdin/stdout, één regel per vraag.
 *
 * Starten:  arnet-parakeet <c-api-bibliotheek> <encoder> <decoder> <joiner> <tokens> <threads> <beam 0|1>
 * Antwoord: "KLAAR" (model geladen) of "FOUT\t<reden>" (en stoppen).
 * Vraag:    "HERKEN\t<pcm-bestand: 16 kHz mono 16-bit, zonder kop>\t<eigen woorden als tokens, gescheiden door />"
 * Antwoord: "TEKST\t<herkende tekst>" of "FOUT\t<reden>".
 * Einde van stdin (ARNET stopt of sluit af): het programma stopt. Stoppen na 10 minuten niets doen regelt ARNET.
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
  /* onnxruntime.dll staat naast de bibliotheek: in die map zoeken. */
  lib_t h = LoadLibraryExW(w, NULL, LOAD_WITH_ALTERED_SEARCH_PATH);
  free(w);
  return h;
}
static void *sym(lib_t h, const char *name) { return (void *)GetProcAddress(h, name); }
static FILE *open_file(const char *path) {
  wchar_t *w = wide(path);
  FILE *f = w ? _wfopen(w, L"rb") : NULL;
  free(w);
  return f;
}
#else
#include <dlfcn.h>
typedef void *lib_t;
static lib_t open_lib(const char *path) { return dlopen(path, RTLD_NOW | RTLD_LOCAL); }
static void *sym(lib_t h, const char *name) { return dlsym(h, name); }
static FILE *open_file(const char *path) { return fopen(path, "rb"); }
#endif

typedef const SherpaOnnxOfflineRecognizer *(*create_rec_t)(const SherpaOnnxOfflineRecognizerConfig *);
typedef const SherpaOnnxOfflineStream *(*create_stream_t)(const SherpaOnnxOfflineRecognizer *);
typedef const SherpaOnnxOfflineStream *(*create_stream_hw_t)(const SherpaOnnxOfflineRecognizer *, const char *);
typedef void (*accept_t)(const SherpaOnnxOfflineStream *, int32_t, const float *, int32_t);
typedef void (*decode_t)(const SherpaOnnxOfflineRecognizer *, const SherpaOnnxOfflineStream *);
typedef const SherpaOnnxOfflineRecognizerResult *(*result_t)(const SherpaOnnxOfflineStream *);
typedef void (*free_result_t)(const SherpaOnnxOfflineRecognizerResult *);
typedef void (*free_stream_t)(const SherpaOnnxOfflineStream *);

/* Eén regel naar ARNET; tabs en regeleinden in de tekst worden spaties. */
static void reply(const char *kind, const char *text) {
  fputs(kind, stdout);
  fputc('\t', stdout);
  for (const char *p = text ? text : ""; *p; ++p) fputc((*p == '\n' || *p == '\r' || *p == '\t') ? ' ' : *p, stdout);
  fputc('\n', stdout);
  fflush(stdout);
}

/* PCM (16-bit, little-endian) inlezen als floats; NULL bij een fout. */
static float *read_pcm(const char *path, int32_t *n) {
  FILE *f = open_file(path);
  if (!f) return NULL;
  if (fseek(f, 0, SEEK_END) != 0) { fclose(f); return NULL; }
  long size = ftell(f);
  if (size < 0 || size > 16000L * 2 * 300) { fclose(f); return NULL; } /* max. 5 minuten */
  rewind(f);
  unsigned char *raw = (unsigned char *)malloc(size > 0 ? (size_t)size : 1);
  float *out = (float *)malloc(sizeof(float) * (size > 1 ? (size_t)size / 2 : 1));
  if (!raw || !out || fread(raw, 1, (size_t)size, f) != (size_t)size) {
    free(raw); free(out); fclose(f);
    return NULL;
  }
  fclose(f);
  *n = (int32_t)(size / 2);
  for (int32_t i = 0; i < *n; ++i) {
    int16_t v = (int16_t)(raw[2 * i] | (raw[2 * i + 1] << 8));
    out[i] = v / 32768.0f;
  }
  free(raw);
  return out;
}

static int run(int argc, char **argv) {
  if (argc != 8) {
    reply("FOUT", "gebruik: arnet-parakeet <bibliotheek> <encoder> <decoder> <joiner> <tokens> <threads> <beam>");
    return 2;
  }
  lib_t lib = open_lib(argv[1]);
  if (!lib) {
    reply("FOUT", "de Sherpa-ONNX-bibliotheek kon niet geladen worden");
    return 1;
  }
  create_rec_t create_rec = (create_rec_t)sym(lib, "SherpaOnnxCreateOfflineRecognizer");
  create_stream_t create_stream = (create_stream_t)sym(lib, "SherpaOnnxCreateOfflineStream");
  create_stream_hw_t create_stream_hw = (create_stream_hw_t)sym(lib, "SherpaOnnxCreateOfflineStreamWithHotwords");
  accept_t accept = (accept_t)sym(lib, "SherpaOnnxAcceptWaveformOffline");
  decode_t decode = (decode_t)sym(lib, "SherpaOnnxDecodeOfflineStream");
  result_t result = (result_t)sym(lib, "SherpaOnnxGetOfflineStreamResult");
  free_result_t free_result = (free_result_t)sym(lib, "SherpaOnnxDestroyOfflineRecognizerResult");
  free_stream_t free_stream = (free_stream_t)sym(lib, "SherpaOnnxDestroyOfflineStream");
  if (!create_rec || !create_stream || !create_stream_hw || !accept || !decode || !result || !free_result || !free_stream) {
    reply("FOUT", "de Sherpa-ONNX-bibliotheek mist functies (andere versie?)");
    return 1;
  }
  int beam = atoi(argv[7]) != 0;
  SherpaOnnxOfflineRecognizerConfig config;
  memset(&config, 0, sizeof(config));
  config.feat_config.sample_rate = 16000;
  config.feat_config.feature_dim = 80;
  config.model_config.transducer.encoder = argv[2];
  config.model_config.transducer.decoder = argv[3];
  config.model_config.transducer.joiner = argv[4];
  config.model_config.tokens = argv[5];
  config.model_config.num_threads = atoi(argv[6]) > 0 ? atoi(argv[6]) : 1;
  config.model_config.provider = "cpu";
  config.model_config.model_type = "nemo_transducer";
  /* Eigen woorden (B371) werken alleen met "modified beam search"; zelfde instellingen als het losse programma. */
  config.decoding_method = beam ? "modified_beam_search" : "greedy_search";
  config.max_active_paths = 4;
  config.hotwords_score = 1.5f;
  const SherpaOnnxOfflineRecognizer *rec = create_rec(&config);
  if (!rec) {
    reply("FOUT", "het model kon niet geladen worden");
    return 1;
  }
  reply("KLAAR", "");
  static char line[1 << 20];
  while (fgets(line, sizeof(line), stdin)) {
    size_t len = strlen(line);
    while (len && (line[len - 1] == '\n' || line[len - 1] == '\r')) line[--len] = 0;
    if (strncmp(line, "HERKEN\t", 7) != 0) {
      reply("FOUT", "onbekende vraag");
      continue;
    }
    char *path = line + 7;
    char *words = strchr(path, '\t');
    if (words) *words++ = 0;
    int32_t n = 0;
    float *samples = read_pcm(path, &n);
    if (!samples) {
      reply("FOUT", "de opname kon niet gelezen worden");
      continue;
    }
    const SherpaOnnxOfflineStream *s = (beam && words && *words) ? create_stream_hw(rec, words) : create_stream(rec);
    if (!s) {
      free(samples);
      reply("FOUT", "kon geen herkenning starten");
      continue;
    }
    accept(s, 16000, samples, n);
    decode(rec, s);
    const SherpaOnnxOfflineRecognizerResult *r = result(s);
    reply("TEKST", r && r->text ? r->text : "");
    if (r) free_result(r);
    free_stream(s);
    free(samples);
  }
  return 0;
}

#ifdef _WIN32
int wmain(int argc, wchar_t **wargv) {
  char **argv = (char **)calloc((size_t)argc + 1, sizeof(char *));
  if (!argv) return 1;
  for (int i = 0; i < argc; ++i) argv[i] = utf8(wargv[i]);
  _setmode(_fileno(stdout), _O_BINARY); /* geen \r\n */
  return run(argc, argv);
}
#else
int main(int argc, char **argv) { return run(argc, argv); }
#endif
