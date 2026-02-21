---
name: django-rest-api
description: Django REST Framework 快速开发技能，帮助快速构建 RESTful API
version: 1.0.0
category: programming
subcategory: python
author: SkillMap Team
license: MIT
---

# Django REST API 开发技能

## 技能简介

本技能专注于 Django REST Framework (DRF) 的快速开发，提供完整的 RESTful API 开发指导。

## 适用场景

当您需要：
- 🚀 快速构建 Django REST API
- 🔧 设计 Serializer 和 ViewSet
- 📝 实现 API 认证和权限控制
- 🧪 编写 API 测试
- 📊 了解 API 最佳实践

## 核心内容

### 1. 项目初始化

```bash
# 创建 Django 项目
django-admin startproject myproject
cd myproject

# 创建应用
python manage.py startapp api

# 安装 DRF
pip install djangorestframework
```

### 2. 配置设置

在 `settings.py` 中添加：

```python
INSTALLED_APPS = [
    ...
    'rest_framework',
    'api',
]

REST_FRAMEWORK = {
    'DEFAULT_AUTHENTICATION_CLASSES': [
        'rest_framework.authentication.TokenAuthentication',
        'rest_framework.authentication.SessionAuthentication',
    ],
    'DEFAULT_PERMISSION_CLASSES': [
        'rest_framework.permissions.IsAuthenticated',
    ],
}
```

### 3. Serializer 定义

```python
# api/serializers.py
from rest_framework import serializers
from .models import Product

class ProductSerializer(serializers.ModelSerializer):
    class Meta:
        model = Product
        fields = '__all__'
```

### 4. ViewSet 实现

```python
# api/views.py
from rest_framework import viewsets
from .models import Product
from .serializers import ProductSerializer

class ProductViewSet(viewsets.ModelViewSet):
    queryset = Product.objects.all()
    serializer_class = ProductSerializer
```

### 5. URL 配置

```python
# api/urls.py
from django.urls import path, include
from rest_framework.routers import DefaultRouter
from .views import ProductViewSet

router = DefaultRouter()
router.register(r'products', ProductViewSet)

urlpatterns = [
    path('', include(router.urls)),
]
```

## 最佳实践

1. **使用 ViewSet 而不是单独的 Views** - 更简洁，自动生成 URL
2. **Serializer 分离验证逻辑** - 保持 Model 和 API 层独立
3. **适当的权限控制** - 使用 IsAuthenticated, IsAdminUser 等
4. **API 版本控制** - 通过 URL 命名空间实现版本管理

## 常见问题

### Q: 如何实现自定义权限？

```python
from rest_framework import permissions

class IsOwnerOrReadOnly(permissions.BasePermission):
    def has_object_permission(self, request, view, obj):
        if request.method in permissions.SAFE_METHODS:
            return True
        return obj.owner == request.user
```

### Q: 如何添加分页？

```python
REST_FRAMEWORK = {
    'DEFAULT_PAGINATION_CLASS': 'rest_framework.pagination.PageNumberPagination',
    'PAGE_SIZE': 10
}
```

## 参考资源

- [Django REST Framework 官方文档](https://www.django-rest-framework.org/)
- [Django 官方文档](https://docs.djangoproject.com/)

---

*技能版本：v1.0.0*
*最后更新：2026-02-21*
