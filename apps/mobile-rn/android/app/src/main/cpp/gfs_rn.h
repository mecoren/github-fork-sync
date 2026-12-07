#ifndef GFS_RN_H
#define GFS_RN_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct GfsRnApp GfsRnApp;

GfsRnApp *gfs_app_create(const char *config_json);
char *gfs_app_last_error(void);
void gfs_app_destroy(GfsRnApp *app);
void gfs_app_free_string(char *text);
char *gfs_app_initial(const GfsRnApp *app);
char *gfs_app_call(const GfsRnApp *app, const char *method, const char *args_json);
char *gfs_app_meta(const GfsRnApp *app);
char *gfs_app_rows(const GfsRnApp *app);
bool gfs_app_pump(const GfsRnApp *app);
char *gfs_app_effects(const GfsRnApp *app);
int64_t gfs_app_scroll_target(const GfsRnApp *app);
char *gfs_app_version(void);
char *gfs_app_nav_pages(void);

#ifdef __cplusplus
}
#endif

#endif
