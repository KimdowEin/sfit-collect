#include "DataCollect.h"

extern "C" {

int ctp_get_system_info(char* sys_info, int* len) {
    return CTP_GetSystemInfo(sys_info, *len);
}

const char* ctp_get_data_collect_api_version(void) {
    return CTP_GetDataCollectApiVersion();
}

}
