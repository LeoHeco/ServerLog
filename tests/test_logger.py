#!/usr/bin/env python3
import asyncio
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent))


async def main():
    print("=" * 60)
    print("测试日志库")
    print("=" * 60)

    try:
        # 测试1: 导入功能
        from src import ServerLogger

        print("✅ 导入成功")

        # 测试2: 获取日志器
        logger = ServerLogger()
        print(f"✅ 获取日志器: {type(logger)}")

        # 测试3: 异步日志
        await logger.info("测试INFO消息")

        # 测试4: 同步日志
        logger.info_sync("测试实例同步INFO")

        # 测试5: 错误日志
        try:
            raise ValueError("测试异常")
        except ValueError as e:
            await logger.error(f"测试错误{e}")

        # 等待日志处理
        await asyncio.sleep(0.5)

        logger.error_sync({"msg": "abc"})

        print("\n" + "=" * 60)
        print("🎉 所有测试通过！")
        print("=" * 60)

        return True

    except Exception as e:
        print(f"\n❌ 测试失败: {e}")
        import traceback
        traceback.print_exc()
        return False


if __name__ == "__main__":
    try:
        success = asyncio.run(main())
        sys.exit(0 if success else 1)
    except KeyboardInterrupt:
        print("\n\n⏹️ 测试中断")
        sys.exit(1)
