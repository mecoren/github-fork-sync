import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'package:flutter/scheduler.dart';

/// 验证用帧耗时/输入延迟记录（`--stats` 或 `GFS_STATS_PATH`）。
///
/// 只在性能测量时启用；每行一个 JSON，写入 `GFS_STATS_PATH`，
/// 默认 `%LOCALAPPDATA%\github-fork-sync\logs\flutter-stats.jsonl`。
class FrameStats {
  FrameStats._();

  static IOSink? _sink;
  static bool _started = false;

  static void start() {
    if (_started) return;
    _started = true;
    final path = _path();
    try {
      final file = File(path);
      file.parent.createSync(recursive: true);
      _sink = file.openWrite(mode: FileMode.append);
    } catch (_) {
      return;
    }
    SchedulerBinding.instance.addTimingsCallback(_onTimings);
  }

  static String _path() {
    final env = Platform.environment['GFS_STATS_PATH'];
    if (env != null && env.isNotEmpty) return env;
    final local = Platform.environment['LOCALAPPDATA'];
    if (local != null && local.isNotEmpty) {
      return '$local\\github-fork-sync\\logs\\flutter-stats.jsonl';
    }
    return 'flutter-stats.jsonl';
  }

  static void _onTimings(List<FrameTiming> timings) {
    final sink = _sink;
    if (sink == null) return;
    for (final timing in timings) {
      sink.writeln(
        jsonEncode({
          'type': 'frame',
          'ts': DateTime.now().microsecondsSinceEpoch,
          'build_us': timing.buildDuration.inMicroseconds,
          'raster_us': timing.rasterDuration.inMicroseconds,
          'total_us':
              (timing.buildDuration + timing.rasterDuration).inMicroseconds,
        }),
      );
    }
  }

  /// 记录一次输入事件到下一帧结束的延迟（近似输入到可见重绘）。
  static void trackPointer(DateTime received) {
    final sink = _sink;
    if (sink == null) return;
    SchedulerBinding.instance.addPostFrameCallback((_) {
      sink.writeln(
        jsonEncode({
          'type': 'input',
          'ts': received.microsecondsSinceEpoch,
          'latency_us': DateTime.now().difference(received).inMicroseconds,
        }),
      );
    });
  }

  static Future<void> stop() async {
    SchedulerBinding.instance.removeTimingsCallback(_onTimings);
    await _sink?.flush();
    await _sink?.close();
    _sink = null;
    _started = false;
  }
}
