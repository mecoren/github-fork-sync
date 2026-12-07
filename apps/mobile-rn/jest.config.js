module.exports = {
  preset: '@react-native/jest-preset',
  setupFiles: ['<rootDir>/jest.setup.js'],
  moduleNameMapper: {
    '\.svg$': '<rootDir>/__mocks__/svgMock.js',
  },
  // pnpm 把包放在 node_modules/.pnpm/<pkg>/node_modules/... 下；默认
  // transformIgnorePatterns 会漏掉这层，导致 React Native 预设的 ESM
  // setup 文件未经 babel 转换而报 "Cannot use import statement"。
  transformIgnorePatterns: [
    'node_modules/(?!(?:\\.pnpm/[^/]+/node_modules/)?(?:@react-native|react-native|@react-native-community|@shopify|react-native-svg|react-native-safe-area-context|react-native-haptic-feedback)/)',
  ],
  testPathIgnorePatterns: ['/node_modules/', '/android/', '/ios/'],
  // 4 个 React Native 测试套件并行时，首个组件渲染在慢机器上会超过默认 5s。
  testTimeout: 15000,
};
