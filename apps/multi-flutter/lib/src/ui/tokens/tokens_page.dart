import 'package:flutter/material.dart';

import '../../bridge/dto.dart';
import '../../state/app_controller.dart';
import '../../theme/gfs_theme.dart';
import '../../theme/tokens.dart';
import '../widgets/gfs_widgets.dart';

/// 令牌页：与 GPUI 相同的添加/编辑表单、已保存列表、当前标记与四项操作。
class GfsTokensPage extends StatefulWidget {
  const GfsTokensPage({super.key, required this.controller});

  final AppController controller;

  @override
  State<GfsTokensPage> createState() => _GfsTokensPageState();
}

class _GfsTokensPageState extends State<GfsTokensPage> {
  final _name = TextEditingController();
  final _value = TextEditingController();
  String? _editingId;
  bool _revealInput = false;

  AppController get _controller => widget.controller;

  @override
  void dispose() {
    _name.dispose();
    _value.dispose();
    super.dispose();
  }

  void _beginEdit(String id) {
    final edit = _controller.editToken(id);
    if (edit == null) return;
    setState(() {
      _editingId = id;
      _name.text = edit.name;
      _value.text = edit.value;
      _revealInput = true;
    });
  }

  void _resetForm() {
    setState(() {
      _editingId = null;
      _name.clear();
      _value.clear();
      _revealInput = false;
    });
  }

  void _save() {
    _controller.saveToken(_name.text, _value.text);
    // 保存失败时 Toast 由 Rust 侧给出；成功则清空表单。
    if (_controller.meta.toast?.kind != 'error') {
      _resetForm();
    }
  }

  @override
  Widget build(BuildContext context) {
    return ValueListenableBuilder<MetaSnapshot>(
      valueListenable: _controller.metaN,
      builder: (context, meta, _) {
        final p = context.palette;
        return ListView(
          padding: const EdgeInsets.all(GfsLayout.pagePadding),
          children: [
            GfsCard(
              padding: const EdgeInsets.all(14),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Row(
                    children: [
                      GfsIcon('key-round', size: 18, color: p.accent),
                      const SizedBox(width: 8),
                      Text(
                        _editingId == null ? '添加 Token' : '编辑 Token',
                        style: context.type.style(14),
                      ),
                    ],
                  ),
                  const SizedBox(height: 10),
                  GfsTextField(
                    controller: _name,
                    hint: '名称，例如 work',
                    onChanged: (_) => setState(() {}),
                  ),
                  const SizedBox(height: 4),
                  GfsTextField(
                    controller: _value,
                    hint: 'ghp_…',
                    obscure: !_revealInput,
                    onChanged: (_) => setState(() {}),
                    suffix: GfsIconButton(
                      icon: _revealInput ? 'eye-off' : 'eye',
                      tooltip: _revealInput ? '隐藏 Token' : '显示 Token',
                      tone: GfsTone.ghost,
                      onPressed: () =>
                          setState(() => _revealInput = !_revealInput),
                    ),
                  ),
                  const SizedBox(height: 12),
                  Row(
                    children: [
                      GfsButton(
                        label: '保存',
                        icon: 'check',
                        tone: GfsTone.accent,
                        onPressed:
                            _name.text.trim().isEmpty ||
                                _value.text.trim().isEmpty
                            ? null
                            : _save,
                      ),
                      const SizedBox(width: 8),
                      if (_editingId != null)
                        GfsButton(
                          label: '取消',
                          onPressed: () {
                            _controller.cancelEditToken();
                            _resetForm();
                          },
                        ),
                    ],
                  ),
                ],
              ),
            ),
            const SizedBox(height: 16),
            Padding(
              padding: const EdgeInsets.only(left: 4, bottom: 6),
              child: Text(
                '已保存的 Token',
                style: context.type.style(11, color: p.muted),
              ),
            ),
            if (meta.tokens.isEmpty)
              GfsCard(
                padding: const EdgeInsets.all(16),
                child: Text(
                  '还没有保存任何 Token。添加后即可加载仓库。',
                  style: context.type.style(12, color: p.muted),
                ),
              )
            else
              for (final token in meta.tokens) ...[
                _TokenCard(
                  token: token,
                  editing: _editingId == token.id,
                  onActivate: () => _controller.activateToken(token.id),
                  onReveal: () => _controller.toggleRevealToken(token.id),
                  onEdit: () => _beginEdit(token.id),
                  onDelete: () => _controller.openDeleteToken(token.id),
                ),
                const SizedBox(height: 8),
              ],
            const SizedBox(height: 12),
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 4),
              child: Text(
                'Token 通过 Android Keystore / iOS Keychain 保护的数据密钥加密，保存为应用私有目录下的 tokens.dat；明文不会写入磁盘。',
                style: context.type.style(11, color: p.faint, height: 1.5),
              ),
            ),
            const SizedBox(height: 16),
          ],
        );
      },
    );
  }
}

class _TokenCard extends StatelessWidget {
  const _TokenCard({
    required this.token,
    required this.editing,
    required this.onActivate,
    required this.onReveal,
    required this.onEdit,
    required this.onDelete,
  });

  final TokenDto token;
  final bool editing;
  final VoidCallback onActivate;
  final VoidCallback onReveal;
  final VoidCallback onEdit;
  final VoidCallback onDelete;

  @override
  Widget build(BuildContext context) {
    final p = context.palette;
    return Container(
      decoration: BoxDecoration(
        color: token.active ? p.selectionTint : p.surface,
        borderRadius: BorderRadius.circular(GfsLayout.cardRadius),
        border: Border.all(
          color: token.active ? p.accent.withValues(alpha: 0.55) : p.stroke,
        ),
      ),
      padding: const EdgeInsets.fromLTRB(12, 6, 2, 6),
      child: Row(
        children: [
          GfsStatusDot(color: token.active ? p.success : p.faint, size: 8),
          const SizedBox(width: 8),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    Flexible(
                      child: Text(
                        token.name,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: context.type.style(13),
                      ),
                    ),
                    if (token.active) ...[
                      const SizedBox(width: 6),
                      Container(
                        padding: const EdgeInsets.symmetric(horizontal: 6),
                        height: 17,
                        alignment: Alignment.center,
                        decoration: BoxDecoration(
                          color: p.accent.withValues(alpha: 0.15),
                          borderRadius: BorderRadius.circular(8.5),
                        ),
                        child: Text(
                          '当前',
                          style: context.type.style(
                            10,
                            color: p.accent,
                            height: 1.1,
                          ),
                        ),
                      ),
                    ],
                    if (editing) ...[
                      const SizedBox(width: 6),
                      Text(
                        '编辑中',
                        style: context.type.style(10, color: p.muted),
                      ),
                    ],
                  ],
                ),
                const SizedBox(height: 2),
                Text(
                  token.revealed ? (token.value ?? token.masked) : token.masked,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: context.type.mono(11, color: p.muted),
                ),
              ],
            ),
          ),
          GfsIconButton(
            icon: 'check',
            tooltip: token.active ? '已是当前 Token' : '设为当前',
            tone: token.active ? GfsTone.accent : GfsTone.ghost,
            onPressed: token.active ? null : onActivate,
          ),
          GfsIconButton(
            icon: token.revealed ? 'eye-off' : 'eye',
            tooltip: token.revealed ? '隐藏明文' : '显示明文',
            tone: GfsTone.ghost,
            onPressed: onReveal,
          ),
          GfsIconButton(
            icon: 'pencil',
            tooltip: '编辑',
            tone: GfsTone.ghost,
            onPressed: onEdit,
          ),
          GfsIconButton(
            icon: 'trash',
            tooltip: '删除',
            tone: GfsTone.ghost,
            onPressed: onDelete,
          ),
        ],
      ),
    );
  }
}
