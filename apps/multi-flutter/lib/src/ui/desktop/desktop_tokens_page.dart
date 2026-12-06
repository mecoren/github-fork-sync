import 'package:flutter/material.dart';

import '../../bridge/dto.dart';
import '../../state/app_controller.dart';
import '../../theme/desktop_metrics.dart';
import '../../theme/gfs_theme.dart';
import '../../theme/palette.dart';
import '../../theme/tokens.dart';
import '../widgets/gfs_widgets.dart';
import 'desktop_widgets.dart';

class DesktopTokensPage extends StatefulWidget {
  const DesktopTokensPage({super.key, required this.controller});

  final AppController controller;

  @override
  State<DesktopTokensPage> createState() => _DesktopTokensPageState();
}

class _DesktopTokensPageState extends State<DesktopTokensPage> {
  final _name = TextEditingController();
  final _value = TextEditingController();
  final _nameFocus = FocusNode();
  final _valueFocus = FocusNode();
  bool _reveal = false;
  String? _editingId;

  @override
  void initState() {
    super.initState();
    _nameFocus.addListener(_redraw);
    _valueFocus.addListener(_redraw);
  }

  void _redraw() => setState(() {});

  @override
  void dispose() {
    _name.dispose();
    _value.dispose();
    _nameFocus.dispose();
    _valueFocus.dispose();
    super.dispose();
  }

  void _save() {
    final ok = widget.controller.saveToken(_name.text, _value.text);
    if (ok) {
      _name.clear();
      _value.clear();
      setState(() {
        _editingId = null;
        _reveal = false;
      });
    }
  }

  void _cancelEdit() {
    widget.controller.cancelEditToken();
    _name.clear();
    _value.clear();
    setState(() {
      _editingId = null;
      _reveal = false;
    });
  }

  void _edit(TokenDto token) {
    final edit = widget.controller.editToken(token.id);
    if (edit == null) return;
    _name.text = edit.name;
    _value.text = edit.value;
    setState(() {
      _editingId = edit.id;
      _reveal = true;
    });
    _nameFocus.requestFocus();
  }

  @override
  Widget build(BuildContext context) {
    final controller = widget.controller;
    return ValueListenableBuilder<MetaSnapshot>(
      valueListenable: controller.metaN,
      builder: (context, meta, _) {
        final palette = context.palette;
        final editing = _editingId != null;
        return Padding(
          padding: const EdgeInsets.all(GfsLayout.pagePadding),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              const DesktopPageHeader(
                title: '令牌',
                subtitle: 'Token 使用当前 Windows 用户的 DPAPI 加密保存在本机',
              ),
              const SizedBox(height: 12),
              Expanded(
                child: SingleChildScrollView(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: [
                      _AddCard(
                        editing: editing,
                        name: _name,
                        value: _value,
                        nameFocus: _nameFocus,
                        valueFocus: _valueFocus,
                        reveal: _reveal,
                        onFieldChanged: () => setState(() {}),
                        onReveal: () => setState(() => _reveal = !_reveal),
                        onSave: _save,
                        onCancel: _cancelEdit,
                      ),
                      const SizedBox(height: 12),
                      Padding(
                        padding: const EdgeInsets.symmetric(vertical: 4),
                        child: Text(
                          '已保存的 Token（${meta.tokens.length}）',
                          style: context.type.style(12, color: palette.muted),
                        ),
                      ),
                      for (final token in meta.tokens) ...[
                        _TokenCard(
                          token: token,
                          editing: _editingId == token.id,
                          onActivate: () => controller.activateToken(token.id),
                          onReveal: () =>
                              controller.toggleRevealToken(token.id),
                          onEdit: () => _edit(token),
                          onDelete: () => controller.openDeleteToken(token.id),
                        ),
                        const SizedBox(height: 8),
                      ],
                      if (meta.tokens.isEmpty)
                        Padding(
                          padding: const EdgeInsets.symmetric(vertical: 28),
                          child: Text(
                            '还没有保存任何 Token。',
                            textAlign: TextAlign.center,
                            style: context.type.style(
                              12.5,
                              color: palette.faint,
                            ),
                          ),
                        ),
                      const SizedBox(height: 4),
                      Container(
                        padding: const EdgeInsets.all(12),
                        decoration: BoxDecoration(
                          color: palette.layer,
                          borderRadius: BorderRadius.circular(6),
                          border: Border.all(color: palette.stroke),
                        ),
                        child: Text(
                          'Token 仅以密文保存在 %APPDATA%\\github-fork-sync\\tokens.dat，所有请求只发送给 api.github.com。',
                          style: context.type.style(11.5, color: palette.muted),
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ],
          ),
        );
      },
    );
  }
}

class _AddCard extends StatelessWidget {
  const _AddCard({
    required this.editing,
    required this.name,
    required this.value,
    required this.nameFocus,
    required this.valueFocus,
    required this.reveal,
    required this.onFieldChanged,
    required this.onReveal,
    required this.onSave,
    required this.onCancel,
  });

  final bool editing;
  final TextEditingController name;
  final TextEditingController value;
  final FocusNode nameFocus;
  final FocusNode valueFocus;
  final bool reveal;
  final VoidCallback onFieldChanged;
  final VoidCallback onReveal;
  final VoidCallback onSave;
  final VoidCallback onCancel;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
      decoration: BoxDecoration(
        color: palette.layer,
        borderRadius: BorderRadius.circular(6),
        border: Border.all(
          color: editing
              ? palette.accent.withValues(alpha: 0.6)
              : palette.stroke,
        ),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              GfsIcon('key-round', size: 20, color: palette.accent),
              const SizedBox(width: 8),
              Text(
                editing ? '编辑 Token' : '添加 Token',
                style: context.type.style(13, color: palette.ink),
              ),
            ],
          ),
          const SizedBox(height: 12),
          Row(
            crossAxisAlignment: CrossAxisAlignment.end,
            children: [
              SizedBox(
                width: 240,
                child: _Field(
                  label: '名称',
                  controller: name,
                  focus: nameFocus,
                  placeholder: '名称',
                  onChanged: (_) => onFieldChanged,
                ),
              ),
              const SizedBox(width: 12),
              Expanded(
                child: _Field(
                  label: 'Token',
                  controller: value,
                  focus: valueFocus,
                  placeholder: 'Token（ghp_…）',
                  obscure: !reveal,
                  onChanged: (_) => onFieldChanged,
                  trailing: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      DesktopIconButton(
                        icon: reveal ? 'eye-off' : 'eye',
                        tooltip: reveal ? '隐藏' : '显示',
                        onPressed: onReveal,
                      ),
                      if (value.text.isNotEmpty)
                        DesktopIconButton(
                          icon: 'circle-x',
                          tooltip: '清除',
                          onPressed: () {
                            value.clear();
                            onFieldChanged();
                          },
                        ),
                    ],
                  ),
                ),
              ),
            ],
          ),
          const SizedBox(height: 12),
          Row(
            children: [
              Expanded(
                child: Text(
                  '建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。',
                  style: context.type.style(12, color: palette.muted),
                ),
              ),
              const SizedBox(width: 12),
              DesktopButton(
                label: editing ? '保存修改' : '保存 Token',
                icon: 'check',
                tone: DesktopTone.accent,
                onPressed: onSave,
              ),
              if (editing) ...[
                const SizedBox(width: 8),
                DesktopButton(label: '取消', onPressed: onCancel),
              ],
            ],
          ),
        ],
      ),
    );
  }
}

class _Field extends StatelessWidget {
  const _Field({
    required this.label,
    required this.controller,
    required this.focus,
    required this.placeholder,
    required this.onChanged,
    this.obscure = false,
    this.trailing,
  });

  final String label;
  final TextEditingController controller;
  final FocusNode focus;
  final String placeholder;
  final ValueChanged<String> onChanged;
  final bool obscure;
  final Widget? trailing;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(label, style: context.type.style(12, color: palette.muted)),
        const SizedBox(height: 4),
        DesktopInputFace(
          focused: focus.hasFocus,
          filled: controller.text.trim().isNotEmpty,
          placeholder: Text(
            placeholder,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: context.type.style(13, color: palette.faint, height: 1.25),
          ),
          child: Row(
            children: [
              const SizedBox(width: 10),
              Expanded(
                child: TextField(
                  controller: controller,
                  focusNode: focus,
                  obscureText: obscure,
                  cursorColor: palette.accent,
                  cursorWidth: 1,
                  style: context.type.style(
                    13,
                    color: palette.ink,
                    height: 1.25,
                  ),
                  decoration: const InputDecoration.collapsed(hintText: ''),
                  onChanged: onChanged,
                ),
              ),
              if (trailing != null) trailing!,
              const SizedBox(width: 6),
            ],
          ),
        ),
      ],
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
    final palette = context.palette;
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
      decoration: BoxDecoration(
        color: palette.layer,
        borderRadius: BorderRadius.circular(6),
        border: Border.all(
          color: token.active
              ? palette.accent.withValues(alpha: 0.55)
              : (editing
                    ? palette.accent.withValues(alpha: 0.6)
                    : palette.stroke),
        ),
      ),
      child: Row(
        children: [
          GfsStatusDot(
            color: token.active ? palette.success : palette.faint,
            size: 7,
          ),
          const SizedBox(width: 12),
          SizedBox(
            width: 160,
            child: Text(
              token.name,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: context.type.style(12.5, color: palette.ink),
            ),
          ),
          const SizedBox(width: 12),
          Expanded(
            child: Text(
              token.revealed ? (token.value ?? token.masked) : token.masked,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: context.type.mono(11.5, color: palette.muted),
            ),
          ),
          if (token.active)
            Container(
              height: 18,
              padding: const EdgeInsets.symmetric(horizontal: 7),
              decoration: BoxDecoration(
                color: palette.accent.withValues(alpha: 0.12),
                borderRadius: BorderRadius.circular(9),
              ),
              alignment: Alignment.center,
              child: Text(
                '当前',
                style: context.type.style(10.5, color: palette.accent),
              ),
            )
          else
            GestureDetector(
              onTap: onActivate,
              child: Container(
                height: 26,
                padding: const EdgeInsets.symmetric(horizontal: 10),
                decoration: BoxDecoration(
                  color: palette.control,
                  borderRadius: BorderRadius.circular(4),
                  border: Border.all(color: palette.stroke),
                ),
                alignment: Alignment.center,
                child: Text(
                  '设为当前',
                  style: context.type.style(12, color: palette.ink),
                ),
              ),
            ),
          const SizedBox(width: 12),
          DesktopIconButton(
            icon: token.revealed ? 'eye-off' : 'eye',
            tooltip: '显示/隐藏',
            onPressed: onReveal,
          ),
          const SizedBox(width: 4),
          DesktopIconButton(icon: 'pencil', tooltip: '编辑', onPressed: onEdit),
          const SizedBox(width: 4),
          DesktopIconButton(icon: 'trash', tooltip: '删除', onPressed: onDelete),
        ],
      ),
    );
  }
}
