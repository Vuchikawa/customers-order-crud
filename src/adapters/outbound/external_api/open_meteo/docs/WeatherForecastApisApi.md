# \WeatherForecastApisApi

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**v1_forecast_get**](WeatherForecastApisApi.md#v1_forecast_get) | **GET** /v1/forecast | Open-Meteo Weather Forecast API



## v1_forecast_get

> models::V1ForecastGet200Response v1_forecast_get(latitude, longitude, hourly, daily, current, minutely_15, elevation, temperature_unit, wind_speed_unit, precipitation_unit, timeformat, timezone, past_days, forecast_days, past_hours, forecast_hours, start_date, end_date, tilt, azimuth, cell_selection, apikey, models)
Open-Meteo Weather Forecast API

Open-Meteo offers free weather forecast APIs for open-source developers and non-commercial use.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**latitude** | **String** | Geographical WGS84 coordinates. Multiple coordinates can be comma separated. | [required] |
**longitude** | **String** |  | [required] |
**hourly** | Option<[**Vec<String>**](String.md)> | A list of weather variables which should be returned. |  |
**daily** | Option<[**Vec<String>**](String.md)> | A list of daily weather variable aggregations. |  |
**current** | Option<[**Vec<String>**](String.md)> | A list of variables to return for the current conditions. |  |
**minutely_15** | Option<[**Vec<String>**](String.md)> | A list of weather variables at 15-minute intervals. |  |
**elevation** | Option<**f32**> |  |  |
**temperature_unit** | Option<**String**> |  |  |[default to celsius]
**wind_speed_unit** | Option<**String**> |  |  |[default to kmh]
**precipitation_unit** | Option<**String**> |  |  |[default to mm]
**timeformat** | Option<**String**> | If format unixtime is selected, all time values are returned in UNIX epoch time. |  |[default to iso8601]
**timezone** | Option<**String**> | Any IANA time zone name is supported. Use auto to resolve the local time zone. |  |
**past_days** | Option<**i32**> | Return past days of data. |  |[default to 0]
**forecast_days** | Option<**i32**> | Number of forecast days. |  |[default to 7]
**past_hours** | Option<**i32**> |  |  |
**forecast_hours** | Option<**i32**> |  |  |
**start_date** | Option<**chrono::NaiveDate**> | Start date of the time interval in ISO 8601 format. |  |
**end_date** | Option<**chrono::NaiveDate**> | End date of the time interval in ISO 8601 format. |  |
**tilt** | Option<**f32**> | Slope tilt in degrees for global_tilted_irradiance calculation. |  |[default to 0]
**azimuth** | Option<**f32**> | Azimuth for global_tilted_irradiance. North=0, East=90, South=180, West=270. |  |[default to 0]
**cell_selection** | Option<**String**> | Grid cell selection preference: land, sea, or nearest. |  |
**apikey** | Option<**String**> | Only required for commercial subscriptions. |  |
**models** | Option<[**Vec<String>**](String.md)> | Manually select one or more weather models. |  |

### Return type

[**models::V1ForecastGet200Response**](_v1_forecast_get_200_response.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

