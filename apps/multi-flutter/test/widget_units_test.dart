import 'package:flutter_test/flutter_test.dart';
import 'package:github_fork_sync/src/theme/fonts.dart';
import 'package:github_fork_sync/src/theme/palette.dart';
import 'package:github_fork_sync/src/theme/tokens.dart';
import 'package:github_fork_sync/src/theme/typography.dart';
import 'package:github_fork_sync/src/ui/repos/repo_row.dart';

void main() {
  test('状态色映射与 GPUI Palette::status 一致', () {
    final p = GfsPalette(GfsTokens.light);
    expect(p.status('behind'), p.warning);
    expect(p.status('ahead'), p.accent);
    expect(p.status('latest'), p.success);
    expect(p.status('synced'), p.success);
    expect(p.status('problem'), p.danger);
    expect(p.status('checking'), p.accent);
    expect(p.status('unknown'), p.faint);
  });

  test('字号缩放只影响字号，不改变行高比例', () {
    final type = GfsType(
      scale: 1.25,
      fonts: GfsFonts.mobile,
      tabularFigures: true,
    );
    expect(type.size(13), 16.25);
    expect(type.style(13).height, 1.4);
    expect(type.style(13).fontVariations!.first.value, 400);
    expect(type.display(22).fontVariations!.first.value, 330);
  });

  test('仓库行固定行高', () {
    expect(GfsRepoRow.extentFor(withDescription: true), 84);
    expect(GfsRepoRow.extentFor(withDescription: false), 62);
  });

  test('亮暗两套分段胶囊都有阴影（control-checked 均不透明）', () {
    expect(GfsPalette(GfsTokens.light).segmentShadow, isNotEmpty);
    expect(GfsPalette(GfsTokens.dark).segmentShadow, isNotEmpty);
  });
}
