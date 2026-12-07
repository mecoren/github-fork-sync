import { render } from '@testing-library/react-native';
import { StyleSheet } from 'react-native';
import type { ColumnDto, RowDto } from '../src/bridge/dto';
import { paletteFor } from '../src/theme/palette';
import { RepoRow } from '../src/ui/repos/RepoRow';
import { GfsThemeProvider } from '../src/ui/ThemeProvider';

const columns: ColumnDto[] = [
  { key: 'name', label: '名称', description: '', width: 280, hidden: false },
  { key: 'status', label: '状态', description: '', width: 130, hidden: false },
  {
    key: 'updated',
    label: '最新提交',
    description: '',
    width: 110,
    hidden: false,
  },
  { key: 'description', label: '描述', description: '', width: 240, hidden: false },
];

const row: RowDto = {
  id: 1,
  fork: true,
  name: 'sample-repo-001',
  owner: 'octocat',
  description: 'demo',
  statusText: '已是最新',
  statusKind: 'latest',
  updated: '1 小时前',
  homepageLabel: null,
  homepageUrl: null,
};

describe('RepoRow', () => {
  it('uses GPUI ink for status text and muted for updated time', async () => {
    const view = await render(
      <GfsThemeProvider theme="dark" fontScale={1} reduceMotion>
        <RepoRow
          row={row}
          columns={columns}
          order={['name', 'status', 'updated', 'description']}
          selected={false}
          detailSelected={false}
          showDescription
          extent={84}
          onTap={() => {}}
          onLongPress={() => {}}
          onCheck={() => {}}
        />
      </GfsThemeProvider>,
    );
    const palette = paletteFor('dark');
    const status = view.getByText('已是最新');
    const updated = view.getByText(/更新 1 小时前/);
    expect(StyleSheet.flatten(status.props.style).color).toBe(palette.ink);
    expect(StyleSheet.flatten(updated.props.style).color).toBe(palette.muted);
  });
});
