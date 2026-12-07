import type { FunctionComponent } from 'react';
import type { SvgProps } from 'react-native-svg';

import ArrowDown from '../../assets/icons/arrow-down.svg';
import ArrowUp from '../../assets/icons/arrow-up.svg';
import Book from '../../assets/icons/book.svg';
import CheckCheck from '../../assets/icons/check-check.svg';
import Check from '../../assets/icons/check.svg';
import ChevronDown from '../../assets/icons/chevron-down.svg';
import ChevronRight from '../../assets/icons/chevron-right.svg';
import ChevronUp from '../../assets/icons/chevron-up.svg';
import CircleAlert from '../../assets/icons/circle-alert.svg';
import CircleCheck from '../../assets/icons/circle-check.svg';
import CircleX from '../../assets/icons/circle-x.svg';
import Columns3 from '../../assets/icons/columns-3.svg';
import Contrast from '../../assets/icons/contrast.svg';
import Copy from '../../assets/icons/copy.svg';
import EyeOff from '../../assets/icons/eye-off.svg';
import Eye from '../../assets/icons/eye.svg';
import GitFork from '../../assets/icons/git-fork.svg';
import Inbox from '../../assets/icons/inbox.svg';
import Info from '../../assets/icons/info.svg';
import KeyRound from '../../assets/icons/key-round.svg';
import List from '../../assets/icons/list.svg';
import Menu from '../../assets/icons/menu.svg';
import Monitor from '../../assets/icons/monitor.svg';
import Moon from '../../assets/icons/moon.svg';
import MoveHorizontal from '../../assets/icons/move-horizontal.svg';
import PanelRight from '../../assets/icons/panel-right.svg';
import Pencil from '../../assets/icons/pencil.svg';
import RefreshCw from '../../assets/icons/refresh-cw.svg';
import RotateCcw from '../../assets/icons/rotate-ccw.svg';
import Search from '../../assets/icons/search.svg';
import Settings from '../../assets/icons/settings.svg';
import SortAscending from '../../assets/icons/sort-ascending.svg';
import SortDescending from '../../assets/icons/sort-descending.svg';
import SquareArrowOutUpRight from '../../assets/icons/square-arrow-out-up-right.svg';
import Sun from '../../assets/icons/sun.svg';
import Trash from '../../assets/icons/trash.svg';
import TriangleAlert from '../../assets/icons/triangle-alert.svg';
import WindowClose from '../../assets/icons/window-close.svg';
import WindowMaximize from '../../assets/icons/window-maximize.svg';
import WindowMinimize from '../../assets/icons/window-minimize.svg';
import WindowRestore from '../../assets/icons/window-restore.svg';

export const ICONS: Record<string, FunctionComponent<SvgProps>> = {
  'arrow-down': ArrowDown,
  'arrow-up': ArrowUp,
  book: Book,
  'check-check': CheckCheck,
  check: Check,
  'chevron-down': ChevronDown,
  'chevron-right': ChevronRight,
  'chevron-up': ChevronUp,
  'circle-alert': CircleAlert,
  'circle-check': CircleCheck,
  'circle-x': CircleX,
  'columns-3': Columns3,
  contrast: Contrast,
  copy: Copy,
  'eye-off': EyeOff,
  eye: Eye,
  'git-fork': GitFork,
  inbox: Inbox,
  info: Info,
  'key-round': KeyRound,
  list: List,
  menu: Menu,
  monitor: Monitor,
  moon: Moon,
  'move-horizontal': MoveHorizontal,
  'panel-right': PanelRight,
  pencil: Pencil,
  'refresh-cw': RefreshCw,
  'rotate-ccw': RotateCcw,
  search: Search,
  settings: Settings,
  'sort-ascending': SortAscending,
  'sort-descending': SortDescending,
  'square-arrow-out-up-right': SquareArrowOutUpRight,
  sun: Sun,
  trash: Trash,
  'triangle-alert': TriangleAlert,
  'window-close': WindowClose,
  'window-maximize': WindowMaximize,
  'window-minimize': WindowMinimize,
  'window-restore': WindowRestore,
};

export type IconName = keyof typeof ICONS;

export function iconKey(name: string): string {
  return name.replace(/\.svg$/, '');
}

export function iconComponent(
  name: string,
): FunctionComponent<SvgProps> | undefined {
  return ICONS[iconKey(name)];
}
