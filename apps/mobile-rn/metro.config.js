const { getDefaultConfig, mergeConfig } = require('@react-native/metro-config');

/**
 * Metro 配置：把 Lucide SVG 在打包期转换成 React 组件。
 * 图标与 GPUI/Flutter 使用同一份 SVG，避免运行时解析。
 *
 * @type {import('@react-native/metro-config').MetroConfig}
 */
const defaultConfig = getDefaultConfig(__dirname);

defaultConfig.transformer = {
  ...defaultConfig.transformer,
  babelTransformerPath: require.resolve('react-native-svg-transformer'),
};
defaultConfig.resolver.assetExts = defaultConfig.resolver.assetExts.filter(
  ext => ext !== 'svg',
);
defaultConfig.resolver.sourceExts = [
  ...defaultConfig.resolver.sourceExts,
  'svg',
];
defaultConfig.resolver.unstable_enablePackageExports = true;

const config = {
  transformer: defaultConfig.transformer,
  resolver: defaultConfig.resolver,
};

module.exports = mergeConfig(defaultConfig, config);
