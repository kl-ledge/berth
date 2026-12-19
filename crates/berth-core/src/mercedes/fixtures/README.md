# Mercedes me fixtures

Hex dumps (one line each) of protobuf messages, serialized on 2026-12-18 by Google's
protobuf runtime from the message descriptors that ReneNulschDE/mbapi2020 (MIT) ships in
`custom_components/mbapi2020/proto/*_pb2.py`. They are synthetic: invented FIN
`W1N0000000TEST001` and VIN `W1N9N00000TEST001`, no real account data.

Server pushes (`PushMessage`):

| File | Content |
| --- | --- |
| `vsu_charging.hex` | field 24, sequence 7, full update keyed by the FIN (the real pushes key a car by its VIN when FIN and VIN differ, seen on 2026-12-19; Berth matches either): soc 72 (measured 1797580174 s), chargingactive true, chargingstatus present with no value (0, CHARGING), charging_power 10.4, endofchargetime 649 (« 10:49 »), endof_charge_time_weekday 3, rangeelectric 297, maxrange 414, selected_charge_program 3 (WORK), charge_programs DEFAULT 100 / INSTANT 100 / HOME 80 / WORK 100, precond_now 1, precond_state.activation_state true, position_lat / position_long / position_heading set (must be ignored), vehicle_data_connection_state 1 |
| `vsu_done.hex` | field 24, sequence 8, full update: soc 80 (measured 1797600000 s), chargingactive false, chargingstatus 1 (END_OF_CHARGE), rangeelectric 331, maxrange 414, selected_charge_program 2 (HOME), charge_programs DEFAULT 100 / HOME 80, endof_charge_time_weekday -1 (NOT_SET, a 10-byte varint), precond_now present with no value (0), precond_state without activation_state |
| `vsu_partial.hex` | field 24, sequence 9, partial update (full_update false): rangeelectric 290, chargingstatus 3 (CABLE_UNPLUGGED), max_soc 90 |
| `cmd_processing.hex` | field 17, sequence 2, VIN → process 123456789: request_id `11111111-2222-3333-4444-555555555555`, type 400 (PRECONDSTART), state 3 (PROCESSING) |
| `cmd_finished.hex` | the same, sequence 3, state 5 (FINISHED) |
| `cmd_failed.hex` | the same, sequence 4, state 6 (FAILED), one error with code `RIS_COULD_NOT_SEND_COMMAND` |
| `pending_request.hex` | field 18, an empty `apptwin_pending_command_request` |
| `assigned_vehicles.hex` | field 19, `assigned_vehicles` with the VIN |
| `data_change_5.hex` | field 21, `data_change_event`: one scope with the VIN, tracking_id `t`, sequence 5 (field 3; field 1 is the scopes) |
| `capabilities_update_6.hex` | field 27, `command_capabilities_update`: sequence 6, the FIN, full_update true, no capability |

Client messages (`ClientMessage`) Berth must produce byte for byte:

| File | Content |
| --- | --- |
| `start_now.hex` | commandRequest: vin `W1N9N00000TEST001`, request_id as above, zev_preconditioning_start { type: now (3) } |
| `stop_now.hex` | commandRequest: same vin and request_id, zev_preconditioning_stop { type: now (3) } |
| `ack_status_7.hex` | acknowledge_vehicle_status_updates { sequence_number: 7 } |
| `ack_command_3.hex` | acknowledge_apptwin_command_status_update_by_vin { sequence_number: 3 } |
| `pending_response.hex` | an empty apptwin_pending_commands_response (`aa0100`, what mbapi2020 sends) |
| `ack_assigned_vehicles.hex` | an empty acknowledge_assigned_vehicles (`ba0100`, what mbapi2020 sends) |
| `ack_data_change_5.hex` | acknowledge_data_change_event { sequence_number: 5 } |
| `ack_capabilities_6.hex` | acknowledge_command_capabilities_update { sequence_number: 6 } |
