import { fireEvent, render } from '@testing-library/react-native';
import type { ReactNode } from 'react';
import { GfsThemeProvider } from '../src/ui/ThemeProvider';
import { Button } from '../src/ui/widgets/Button';
import { Checkbox } from '../src/ui/widgets/Checkbox';
import { Segmented } from '../src/ui/widgets/Segmented';

function wrap(children: ReactNode) {
  return (
    <GfsThemeProvider theme="dark" fontScale={1} reduceMotion>
      {children}
    </GfsThemeProvider>
  );
}

describe('design system widgets', () => {
  it('runs the button action', async () => {
    const onPressed = jest.fn();
    const view = await render(wrap(<Button label="保存" onPressed={onPressed} />));
    await fireEvent.press(view.getByText('保存'));
    expect(onPressed).toHaveBeenCalledTimes(1);
  });

  it('toggles a checkbox with the next value', async () => {
    const onChanged = jest.fn();
    const view = await render(
      wrap(<Checkbox checked={false} onChanged={onChanged} />),
    );
    await fireEvent.press(view.getByRole('checkbox'));
    expect(onChanged).toHaveBeenCalledWith(true);
  });

  it('selects a segmented option', async () => {
    const onSelected = jest.fn();
    const view = await render(
      wrap(
        <Segmented
          segments={[
            { key: 'system', label: '跟随系统' },
            { key: 'dark', label: '暗' },
          ]}
          selected="system"
          onSelected={onSelected}
        />,
      ),
    );
    await fireEvent.press(view.getByText('暗'));
    expect(onSelected).toHaveBeenCalledWith('dark');
  });
});
